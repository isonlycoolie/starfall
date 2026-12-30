//! Bringing something straight to how it should end up: a page to a share of its height, words in a text marked.
use super::{element::plain, Element, Reader};
use crate::feed::{middle, span, Control};
use crate::machine::desktop::{frame, hwnd, Window};
use crate::machine::{high, until, Rect};
use windows::core::BSTR;
use windows::Win32::System::Ole::{SafeArrayDestroy, SafeArrayGetElement, SafeArrayGetUBound};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;

const MOST_STEPS: usize = 40;
/// So many lines of a text are marked at most, four numbers each.
const LINES: i32 = 40;

/// How a thing scrolls up and down, if it does.
fn scrolls(el: &IUIAutomationElement) -> Option<IUIAutomationScrollPattern> {
    unsafe {
        let p: IUIAutomationScrollPattern = el.GetCurrentPatternAs(UIA_ScrollPatternId).ok()?;
        p.CurrentVerticallyScrollable().ok()?.as_bool().then_some(p)
    }
}

impl Reader {
    /// What closed menus hold. On Windows they hold nothing until they are opened.
    pub(crate) fn menus(&self, _: Window) -> Vec<Control> {
        vec![]
    }
    /// Scrolls what holds this control, or what lies in the middle of the window, to so many hundredths of all there
    /// is. False if it cannot be done.
    pub(crate) fn scroll_to(&self, w: Window, c: Option<&Control>, share: f64) -> bool {
        if high::through(w) {
            return high::scroll_to(w, c, share);
        }
        let from = match c {
            Some(c) => c.el.here().ok().cloned(),
            None => unsafe { self.uia.ElementFromPoint(middle(frame(w))) }.ok(),
        };
        let found = from.and_then(|el| self.around(el)).or_else(|| if c.is_none() { self.largest(w) } else { None });
        let Some(p) = found else { return false };
        let now = || unsafe { p.CurrentVerticalScrollPercent() }.unwrap_or(-1.0);
        let was = now();
        // Some lists only stop at whole rows, so moving at all counts too.
        unsafe { p.SetScrollPercent(UIA_ScrollPatternNoScroll, share) }.is_ok()
            && (until(800, || (now() - share).abs() < 3.0) || now() != was)
    }
    fn around(&self, mut el: IUIAutomationElement) -> Option<IUIAutomationScrollPattern> {
        let up = unsafe { self.uia.ControlViewWalker() }.ok()?;
        for _ in 0..MOST_STEPS {
            if let Some(p) = scrolls(&el) {
                return Some(p);
            }
            el = unsafe { up.GetParentElement(&el) }.ok()?
        }
        None
    }
    fn largest(&self, w: Window) -> Option<IUIAutomationScrollPattern> {
        unsafe {
            let can = VARIANT::from(true);
            let can = self.uia.CreatePropertyCondition(UIA_ScrollVerticallyScrollablePropertyId, &can).ok()?;
            let all = self.uia.ElementFromHandle(hwnd(w)).ok()?.FindAll(TreeScope_Descendants, &can).ok()?;
            let size = |e: &IUIAutomationElement| {
                let r = e.CurrentBoundingRectangle().unwrap_or_default();
                (r.right - r.left) as i64 * (r.bottom - r.top) as i64
            };
            (0..all.Length().ok()?).filter_map(|i| all.GetElement(i).ok()).max_by_key(size).and_then(|e| scrolls(&e))
        }
    }
}

fn said(r: &IUIAutomationTextRange) -> String {
    unsafe { r.GetText(-1) }.map(|t| plain(&t.to_string())).unwrap_or_default()
}

/// Where these words stand. Pages in Edge and Chrome answer with a place that is one letter too far for every
/// paragraph before it, so what is there is read again, and searched for closer by.
unsafe fn exactly(all: &IUIAutomationTextRange, words: &str) -> windows::core::Result<IUIAutomationTextRange> {
    let find = |r: &IUIAutomationTextRange| {
        let find = |words: &str| r.FindText(&BSTR::from(words), false, false);
        // Rich text ends its lines with a lone return.
        find(words).or_else(|_| find(&words.replace('\n', "\r")))
    };
    let length = |s: &str| s.encode_utf16().count() as i32;
    let (start, end) = (TextPatternRangeEndpoint_Start, TextPatternRangeEndpoint_End);
    // Near the end, one letter too far can be beyond it.
    let mut part = find(all).or_else(|_| all.Clone())?;
    for _ in 0..6 {
        if said(&part) == plain(words) {
            return Ok(part);
        }
        let text = all.GetText(-1)?.to_string();
        let Some(at) = text.find(words) else { break };
        let before = all.Clone()?;
        before.MoveEndpointByRange(end, &part, start)?;
        let too_far = length(&before.GetText(-1)?.to_string()) - length(&text[..at]);
        part.MoveEndpointByUnit(start, TextUnit_Character, -too_far)?;
        part.MoveEndpointByRange(end, &part, start)?;
        let near = part.Clone()?;
        near.ExpandToEnclosingUnit(TextUnit_Paragraph)?;
        match find(&near) {
            Ok(there) => part = there,
            Err(_) => drop(part.MoveEndpointByUnit(end, TextUnit_Character, length(words))?),
        }
    }
    Err(windows::Win32::Foundation::E_FAIL.into())
}

/// A part for every line of it that can be seen now.
unsafe fn lines(part: &IUIAutomationTextRange) -> windows::core::Result<Vec<Rect>> {
    let array = part.GetBoundingRectangles()?;
    if array.is_null() {
        return Ok(vec![]);
    }
    let one = |i: i32| {
        let mut x = 0f64;
        let _ = SafeArrayGetElement(array, &i, &mut x as *mut _ as *mut _);
        x.round() as i32
    };
    let last = SafeArrayGetUBound(array, 1).unwrap_or(-1).min(LINES * 4 - 1);
    let all: Vec<i32> = (0..=last).map(one).collect();
    let _ = SafeArrayDestroy(array);
    let rect = |r: &[i32]| Rect { left: r[0], top: r[1], right: r[0] + r[2], bottom: r[1] + r[3] };
    Ok(all.chunks_exact(4).filter(|r| r[2] > 0 && r[3] > 0).map(rect).collect())
}

impl Element {
    /// Where these words stand on the screen, line by line, after bringing them into view. Empty if nobody can say.
    pub fn place_of(&self, words: &str) -> Vec<Rect> {
        if matches!(self, Element::Far(_)) {
            return vec![];
        }
        let found = self.whole().and_then(|all| unsafe {
            let part = exactly(&all, words)?;
            let mut shown = lines(&part)?;
            if shown.is_empty() {
                part.ScrollIntoView(true)?;
                until(800, || {
                    shown = lines(&part).unwrap_or_default();
                    !shown.is_empty()
                });
            }
            Ok(shown)
        });
        found.unwrap_or_default()
    }
    /// Marks these words, or all from the first to the last.
    pub fn select(&self, from: &str, to: Option<&str>) -> Result<(), String> {
        let el = match self {
            Element::Far(id) => return high::select(*id, from, to),
            Element::Here(el) => el,
        };
        span(&self.all_text(), from, to)?;
        self.mark(el, from, to).map_err(|_| "it does not let its text be marked: drag over it, or use keys".to_string())
    }
    fn mark(&self, el: &IUIAutomationElement, from: &str, to: Option<&str>) -> windows::core::Result<()> {
        unsafe {
            let whole = self.whole()?;
            let part = exactly(&whole, from)?;
            if let Some(to) = to {
                whole.MoveEndpointByRange(TextPatternRangeEndpoint_Start, &part, TextPatternRangeEndpoint_End)?;
                let last = exactly(&whole, to)?;
                part.MoveEndpointByRange(TextPatternRangeEndpoint_End, &last, TextPatternRangeEndpoint_End)?;
            }
            part.Select()?;
            let _ = part.ScrollIntoView(true);
            // Some say yes and mark nothing.
            let text: IUIAutomationTextPattern = el.GetCurrentPatternAs(UIA_TextPatternId)?;
            let marked =
                || text.GetSelection().and_then(|all| all.GetElement(0)).is_ok_and(|r| said(&r) == said(&part));
            until(500, marked).then_some(()).ok_or(windows::Win32::Foundation::E_FAIL.into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::Kind;
    use std::sync::mpsc::channel;
    use windows::core::{w, HSTRING};
    use windows::Win32::UI::WindowsAndMessaging::*;

    /// A window of our own with sixty lines of text, that never takes the keyboard.
    fn page() -> (Window, impl FnOnce()) {
        let (tell, hear) = channel();
        std::thread::spawn(move || unsafe {
            let text: Vec<String> = (1..=60).map(|n| format!("This is line {n}.")).collect();
            let ex = WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
            let made = CreateWindowExW(ex, w!("STATIC"), w!(""), WS_POPUP, 40, 40, 320, 200, None, None, None, None);
            let (made, text) = (made.unwrap(), HSTRING::from(text.join("\r\n")));
            let style = WS_CHILD | WS_VISIBLE | WS_VSCROLL | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL) as u32);
            let (ex, on) = (WINDOW_EX_STYLE(0), Some(made));
            CreateWindowExW(ex, w!("EDIT"), &text, style, 0, 0, 320, 200, on, None, None, None).unwrap();
            let _ = ShowWindow(made, SW_SHOWNOACTIVATE);
            tell.send(made.0 as isize).unwrap();
            let mut m = MSG::default();
            while IsWindow(Some(made)).as_bool() && GetMessageW(&mut m, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        });
        let w = hear.recv().unwrap();
        (w, move || drop(unsafe { PostMessageW(Some(hwnd(w)), WM_CLOSE, Default::default(), Default::default()) }))
    }

    #[test]
    #[ignore = "needs a real Windows desktop"]
    fn a_text_is_marked_and_scrolled_straight_to_where_it_should_be() {
        let (w, close) = page();
        let reader = Reader::new().unwrap();
        let mut c = None;
        until(3000, || {
            let all = reader.read(w).map(|f| f.controls).unwrap_or_default();
            c = all.into_iter().find(|c| matches!(c.kind, Kind::Doc | Kind::Field));
            c.is_some()
        });
        let el = &c.as_ref().expect("the text is a control").el;
        let shown = el.place_of("line 3.");
        let marked = el.select("line 7.", Some("line 9."));
        let twice = el.select("This is", None);
        let none = el.select("line 99", None);
        let down = reader.scroll_to(w, c.as_ref(), 100.0);
        let up = reader.scroll_to(w, c.as_ref(), 0.0);
        close();
        assert!(shown.len() == 1 && shown[0].left >= 40 && shown[0].right <= 360, "{shown:?}");
        assert_eq!(marked, Ok(()));
        assert!(twice.unwrap_err().contains("more than once") && none.unwrap_err().contains("not in the text"));
        assert!(down && up, "down {down}, up {up}");
    }
}
