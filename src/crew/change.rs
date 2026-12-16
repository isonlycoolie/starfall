//! Changing what a control holds with the real pointer and keys, then making sure it does hold it.
use super::worker::*;
use crate::desktop::{family, hwnd};
use crate::feed::{middle, Control, Kind};
use windows::Win32::Foundation::{LPARAM, POINT, WPARAM};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_GETTEXT};

fn is_on(c: &Control) -> Option<bool> {
    let p = unsafe { c.el.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId) }.ok()?;
    unsafe { p.CurrentToggleState() }.ok().map(|s| s == ToggleState_On)
}

/// What a list shows as chosen. Old ones only say it to whoever asks their window.
fn chosen(c: &Control) -> String {
    let own = unsafe { c.el.CurrentNativeWindowHandle() }.unwrap_or_default();
    if own.is_invalid() {
        return c.value_now();
    }
    let mut b = [0u16; 256];
    let n = unsafe { SendMessageW(own, WM_GETTEXT, Some(WPARAM(256)), Some(LPARAM(b.as_mut_ptr() as isize))) };
    String::from_utf16_lossy(&b[..(n.0 as usize).min(256)])
}

impl Worker {
    pub(super) fn set(&mut self, c: &Control, text: &str) -> Result<(), String> {
        if c.kind == Kind::Slider {
            let number = text.trim_end_matches(|x: char| !x.is_ascii_digit());
            let v: f64 = number.parse().map_err(|_| "a slider needs a number")?;
            let p = unsafe { c.el.GetCurrentPatternAs::<IUIAutomationRangeValuePattern>(UIA_RangeValuePatternId) };
            return p.and_then(|p| unsafe { p.SetValue(v) }).map_err(|e| e.to_string());
        }
        let (at, goal) = (self.spot(c)?, text.trim_end_matches('\n'));
        let hand = self.hand()?;
        hand.click(at, c.window)?;
        if c.kind == Kind::Combo {
            nap(40);
            hand.keys("ctrl+a")?;
            hand.type_text(&format!("{goal}\n"), c.window)?
        } else {
            until(300, || unsafe { c.el.CurrentHasKeyboardFocus() }.is_ok_and(|b| b.as_bool()));
            if !c.value_now().is_empty() {
                hand.select_field()?;
                if goal.is_empty() {
                    hand.keys("delete")?
                }
            }
            hand.type_text(goal, c.window)?
        }
        if !until(900, || c.value_now() == goal) && !c.value_now().is_empty() {
            return Err(format!("it now holds {:?}", c.value_now()));
        }
        if text.ends_with('\n') && c.kind != Kind::Combo {
            hand.keys("enter")?
        }
        Ok(())
    }

    pub(super) fn check(&mut self, c: &Control, on: bool) -> Result<(), String> {
        if is_on(c) != Some(on) {
            let at = self.spot(c)?;
            self.hand()?.click(at, c.window)?;
            if !until(500, || is_on(c) == Some(on)) {
                return Err("it did not change".into());
            }
        }
        Ok(())
    }

    pub(super) fn pick(&mut self, c: &Control, option: &str) -> Result<(), String> {
        let at = self.spot(c)?;
        self.hand()?.click(at, c.window)?;
        let mut spot = None;
        until(800, || {
            spot = self.option_at(c, option);
            spot.is_some()
        });
        let spot = spot.ok_or(format!("{option:?} is not in the list"))?;
        self.hand()?.click(spot, c.window)?;
        let right = || matches!(chosen(c).as_str(), s if s.is_empty() || s == option);
        if until(600, right) {
            Ok(())
        } else {
            Err(format!("it now shows {:?}", chosen(c)))
        }
    }

    /// The list may open inside the control or in a window of its own.
    fn option_at(&self, c: &Control, option: &str) -> Option<POINT> {
        let named = self.reader.name_is(option).ok()?;
        let windows = family(c.window).into_iter();
        let mut roots = vec![c.el.clone()];
        roots.extend(windows.filter_map(|w| unsafe { self.reader.uia.ElementFromHandle(hwnd(w)) }.ok()));
        roots.iter().find_map(|root| unsafe {
            let item = root.FindFirst(TreeScope_Descendants, &named).ok()?;
            let kind = item.CurrentControlType().ok()?;
            if kind != UIA_ListItemControlTypeId && kind != UIA_MenuItemControlTypeId {
                return None;
            }
            if item.CurrentIsOffscreen().is_ok_and(|b| b.as_bool()) {
                let p = item.GetCurrentPatternAs::<IUIAutomationScrollItemPattern>(UIA_ScrollItemPatternId);
                let _ = p.and_then(|p| p.ScrollIntoView());
                nap(60)
            }
            item.CurrentBoundingRectangle().ok().filter(|r| r.right > r.left).map(middle)
        })
    }
}
