//! Reads a window in one round trip.
use super::element::{kind, plain, Element};
use crate::feed::{middle, worth_telling, Control, Found, Kind, Limits};
use crate::machine::desktop::{family, hwnd, Window};
use crate::machine::{high, Point, Rect};
use std::time::Duration;

/// A window that takes longer, or holds more, is told as far as it was read.
const LONGEST: Duration = Duration::from_secs(5);
const MOST: usize = 20_000;

/// What the helper said went wrong, as Windows would say it.
fn far_failed(why: String) -> windows::core::Error {
    windows::core::Error::new(windows::Win32::Foundation::E_FAIL, why)
}
use windows::core::{Interface, Result, BSTR};
use windows::Win32::System::{Com::*, Ole::*, Variant::*};
use windows::Win32::UI::Accessibility::*;

pub struct Reader {
    pub(super) uia: IUIAutomation,
    wanted: IUIAutomationCacheRequest,
    any: IUIAutomationCondition,
}

const PROPERTIES: [UIA_PROPERTY_ID; 15] = [
    UIA_NamePropertyId,
    UIA_ControlTypePropertyId,
    UIA_IsEnabledPropertyId,
    UIA_IsOffscreenPropertyId,
    UIA_IsPasswordPropertyId,
    UIA_ValueValuePropertyId,
    UIA_ToggleToggleStatePropertyId,
    UIA_SelectionItemIsSelectedPropertyId,
    UIA_BoundingRectanglePropertyId,
    UIA_RuntimeIdPropertyId,
    UIA_AcceleratorKeyPropertyId,
    UIA_HelpTextPropertyId,
    UIA_HasKeyboardFocusPropertyId,
    UIA_ExpandCollapseExpandCollapseStatePropertyId,
    UIA_RangeValueValuePropertyId,
];
const PATTERNS: [UIA_PATTERN_ID; 5] = [
    UIA_RangeValuePatternId,
    UIA_ValuePatternId,
    UIA_TogglePatternId,
    UIA_SelectionItemPatternId,
    UIA_ExpandCollapsePatternId,
];

impl Reader {
    pub fn new() -> Result<Reader> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let uia: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_ALL)?;
            // A program that does not answer must not hold us up.
            let patience: IUIAutomation2 = uia.cast()?;
            patience.SetConnectionTimeout(2000)?;
            patience.SetTransactionTimeout(6000)?;
            let wanted = uia.CreateCacheRequest()?;
            PROPERTIES.iter().try_for_each(|p| wanted.AddProperty(*p))?;
            PATTERNS.iter().try_for_each(|p| wanted.AddPattern(*p))?;
            let any = uia.ControlViewCondition()?;
            Ok(Reader { uia, wanted, any })
        }
    }
    /// Everything in a window.
    pub fn read(&self, w: Window) -> Result<Found> {
        if high::through(w) {
            return high::read(w).map_err(far_failed);
        }
        let (mut found, mut limits) = (vec![], Limits::new(LONGEST, MOST));
        self.walk(&unsafe { self.uia.ElementFromHandle(hwnd(w)) }?, (w, false), &mut limits, &mut found)?;
        Ok(worth_telling(found, &limits))
    }
    /// Goes down one level at a time. A page can be thousands of controls long, so inside one only what is
    /// in view is walked; the rest is there as text (see `page`).
    fn walk(
        &self,
        from: &IUIAutomationElement,
        (w, in_page): (Window, bool),
        limits: &mut Limits,
        found: &mut Vec<Control>,
    ) -> Result<()> {
        unsafe {
            let all = from.FindAllBuildCache(TreeScope_Children, &self.any, &self.wanted)?;
            for i in 0..all.Length()? {
                if !limits.count() {
                    break;
                }
                let el = all.GetElement(i)?;
                let (out_of_view, c) = (el.CachedIsOffscreen()?.as_bool(), control(el.clone(), w)?);
                // What is inside these only repeats their name.
                let whole = c.as_ref().is_some_and(|c| !c.name.is_empty() && c.kind.is_single());
                let page = in_page || c.as_ref().is_some_and(|c| c.kind == Kind::Doc);
                limits.on_pages += c.iter().filter(|c| in_page && c.kind != Kind::Doc && !c.is_silent()).count();
                found.extend(c);
                if whole || (in_page && out_of_view) || !limits.enter(&key(&el)) {
                    continue;
                }
                let inside = self.walk(&el, (w, page), limits, found);
                limits.leave();
                limits.partial |= inside.is_err_and(|e| !is_gone(&e))
            }
        }
        Ok(())
    }
    /// What stands around a control: all in the part of the window that is `up` steps above it. None if it is gone, if
    /// that is a whole page or window, or if there are more than `most`.
    pub(crate) fn near(&self, c: &Control, up: usize, most: usize) -> Option<Vec<Control>> {
        unsafe {
            // Parts that only hold others together are left out of every other view.
            let walker = self.uia.RawViewWalker().ok()?;
            let mut el = c.el.here().ok()?.clone();
            for _ in 0..up {
                el = walker.GetParentElement(&el).ok()?;
                if [UIA_DocumentControlTypeId, UIA_WindowControlTypeId].contains(&el.CurrentControlType().ok()?) {
                    return None;
                }
            }
            let all = el.FindAllBuildCache(TreeScope_Descendants, &self.any, &self.wanted).ok()?;
            let n = all.Length().ok().filter(|n| *n > 0 && *n as usize <= most)?;
            let each = (0..n).map(|i| control(all.GetElement(i)?, c.window));
            let mut found: Vec<Control> = each.collect::<Result<Vec<_>>>().ok()?.into_iter().flatten().collect();
            if !found.iter().any(|f| f.key == c.key) {
                // Some programs leave out the one that was asked about. Where it belongs is known only if it is first.
                let now = control(c.el.here().ok()?.BuildUpdatedCache(&self.wanted).ok()?, c.window).ok()??;
                if !found.iter().all(|f| comes_after(f.rect, now.rect)) {
                    return None;
                }
                found.insert(0, now)
            }
            Some(found)
        }
    }
    /// Only what carries exactly this name. Much faster than everything.
    pub fn read_named(&self, w: Window, name: &str) -> Result<Vec<Control>> {
        if high::through(w) {
            return high::named(w, name).map_err(far_failed);
        }
        self.find(w, &self.name_is(name)?)
    }
    fn name_is(&self, name: &str) -> Result<IUIAutomationCondition> {
        unsafe { self.uia.CreatePropertyCondition(UIA_NamePropertyId, &VARIANT::from(BSTR::from(name))) }
    }
    fn find(&self, w: Window, which: &IUIAutomationCondition) -> Result<Vec<Control>> {
        unsafe {
            let root = self.uia.ElementFromHandle(hwnd(w))?;
            let all = root.FindAllBuildCache(TreeScope_Subtree, which, &self.wanted)?;
            let each = (0..all.Length()?).map(|i| control(all.GetElement(i)?, w));
            Ok(each.collect::<Result<Vec<_>>>()?.into_iter().flatten().collect())
        }
    }
    /// Something on a page that carries these words and can be used.
    pub(crate) fn usable_at(&self, page: &Control, words: &str) -> Option<Control> {
        if let Element::Far(id) = page.el {
            return high::text_at(page, id, words);
        }
        self.find_text(page, words).ok().flatten()
    }
    fn find_text(&self, page: &Control, words: &str) -> Result<Option<Control>> {
        unsafe {
            let mut el = page.el.whole()?.FindText(&BSTR::from(words), false, true)?.GetEnclosingElement()?;
            let up = self.uia.ControlViewWalker()?;
            // The words are inside the link or button, a few steps down.
            for _ in 0..5 {
                let c = control(el.BuildUpdatedCache(&self.wanted)?, page.window)?;
                if let Some(c) = c.filter(|c| !c.kind.is_label() && c.kind != Kind::Image) {
                    return Ok(Some(c));
                }
                el = up.GetParentElement(&el)?
            }
            Ok(None)
        }
    }
    /// Where a choice of an open list is. The list may open inside the control or in a window of its own.
    pub(crate) fn option_at(&self, c: &Control, option: &str) -> Option<Point> {
        if let Element::Far(id) = c.el {
            return high::option_at(c, id, option);
        }
        let named = self.name_is(option).ok()?;
        let windows = family(c.window).into_iter();
        let mut roots = vec![c.el.here().ok()?.clone()];
        roots.extend(windows.filter_map(|w| unsafe { self.uia.ElementFromHandle(hwnd(w)) }.ok()));
        roots.iter().find_map(|root| unsafe {
            let item = root.FindFirst(TreeScope_Descendants, &named).ok()?;
            let kind = item.CurrentControlType().ok()?;
            if kind != UIA_ListItemControlTypeId && kind != UIA_MenuItemControlTypeId {
                return None;
            }
            if item.CurrentIsOffscreen().is_ok_and(|b| b.as_bool()) {
                let p = item.GetCurrentPatternAs::<IUIAutomationScrollItemPattern>(UIA_ScrollItemPatternId);
                let _ = p.and_then(|p| p.ScrollIntoView());
                std::thread::sleep(std::time::Duration::from_millis(60))
            }
            item.CurrentBoundingRectangle().ok().filter(|r| r.right > r.left).map(middle)
        })
    }
}

/// To the right of it, or below, as one reads.
fn comes_after(r: Rect, first: Rect) -> bool {
    r.left >= first.right - 1 || r.top >= first.bottom - 1
}

/// A part may vanish while it is read. That is no part that did not answer.
fn is_gone(e: &windows::core::Error) -> bool {
    e.code().is_ok() || e.code().0 as u32 == UIA_E_ELEMENTNOTAVAILABLE
}

unsafe fn control(el: IUIAutomationElement, window: Window) -> Result<Option<Control>> {
    let Some(kind) = kind(el.CachedControlType()?) else { return Ok(None) };
    let (out_of_view, rect) = (el.CachedIsOffscreen()?.as_bool(), el.CachedBoundingRectangle()?);
    if !out_of_view && rect.right <= rect.left {
        return Ok(None);
    }
    let focused = el.CachedHasKeyboardFocus()?.as_bool();
    let name = el.CachedName().unwrap_or_default().to_string();
    let help = el.CachedHelpText().unwrap_or_default().to_string();
    // What is in a password field is never read.
    let value = if el.CachedIsPassword()?.as_bool() { String::new() } else { value(&el, kind, out_of_view, focused) };
    Ok(Some(Control {
        key: key(&el),
        kind,
        state: state(&el)?,
        disabled: !el.CachedIsEnabled()?.as_bool(),
        value,
        shortcut: el.CachedAcceleratorKey().unwrap_or_default().to_string(),
        help: if help == name { String::new() } else { help },
        name,
        out_of_view,
        focused,
        rect,
        window,
        el: Element::Here(el),
    }))
}

unsafe fn value(el: &IUIAutomationElement, kind: Kind, out_of_view: bool, focused: bool) -> String {
    if kind == Kind::Slider {
        let p = el.GetCachedPatternAs::<IUIAutomationRangeValuePattern>(UIA_RangeValuePatternId);
        return p.and_then(|p| p.CachedValue()).map(|v| v.to_string()).unwrap_or_default();
    }
    let p = el.GetCachedPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId);
    let value = plain(&p.and_then(|p| p.CachedValue()).unwrap_or_default().to_string());
    // Some places keep their words in a text layer instead of a value.
    let layered = kind == Kind::Doc || (kind == Kind::Field && focused);
    if value.is_empty() && layered && !out_of_view {
        let p = el.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId);
        return plain(&p.and_then(|p| p.DocumentRange()?.GetText(1500)).unwrap_or_default().to_string());
    }
    value
}

unsafe fn state(el: &IUIAutomationElement) -> Result<&'static str> {
    if let Ok(p) = el.GetCachedPatternAs::<IUIAutomationExpandCollapsePattern>(UIA_ExpandCollapsePatternId) {
        match p.CachedExpandCollapseState()? {
            ExpandCollapseState_Collapsed => return Ok("closed"),
            ExpandCollapseState_Expanded => return Ok("open"),
            _ => {}
        }
    }
    if let Ok(p) = el.GetCachedPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId) {
        return Ok(match p.CachedToggleState()? {
            ToggleState_On => "on",
            ToggleState_Indeterminate => "mixed",
            _ => "off",
        });
    }
    if let Ok(p) = el.GetCachedPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId) {
        if p.CachedIsSelected()?.as_bool() {
            return Ok("selected");
        }
    }
    Ok("")
}

/// Ids are a few numbers long. A program without one gives a marker instead of an array: reading that as an array
/// made up lengths of millions (seen in Qt programs such as LMMS).
const KEY_PARTS: i32 = 16;

unsafe fn key(el: &IUIAutomationElement) -> Vec<i32> {
    let Ok(v) = el.GetCachedPropertyValue(UIA_RuntimeIdPropertyId) else { return vec![] };
    if v.Anonymous.Anonymous.vt != VARENUM(VT_ARRAY.0 | VT_I4.0) {
        return vec![];
    }
    let array = v.Anonymous.Anonymous.Anonymous.parray;
    if array.is_null() {
        return vec![];
    }
    let part = |i: i32| {
        let mut x = 0i32;
        let _ = SafeArrayGetElement(array, &i, &mut x as *mut _ as *mut _);
        x
    };
    (0..=SafeArrayGetUBound(array, 1).unwrap_or(-1).min(KEY_PARTS - 1)).map(part).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_is_first_only_if_nothing_stands_before_it() {
        let at = |left, top, right, bottom| Rect { left, top, right, bottom };
        let label = at(100, 50, 130, 70);
        assert!(comes_after(at(130, 50, 160, 70), label) && comes_after(at(10, 70, 60, 90), label));
        assert!(!comes_after(at(60, 50, 100, 70), label) && !comes_after(at(100, 20, 160, 40), label));
    }
}
