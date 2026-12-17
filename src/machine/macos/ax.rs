//! How a Mac describes what is in a program: elements, each with attributes that have a name.
//! Asking one that does not exist, or no longer, gives nothing.
use super::{Point, Rect};
use objc2_application_services::{
    AXCopyMultipleAttributeOptions, AXError, AXIsProcessTrusted, AXUIElement, AXValue, AXValueType,
};
use objc2_core_foundation::{
    CFArray, CFBoolean, CFNumber, CFRetained, CFString, CFType, CGPoint, CGRect, CGSize, Type, CFURL,
};
use std::ptr::NonNull;
use std::sync::Once;

extern "C-unwind" {
    /// The number the window server knows a window by. Nothing public tells it.
    fn _AXUIElementGetWindow(element: &AXUIElement, window: *mut u32) -> AXError;
}

#[derive(Clone, PartialEq)]
pub struct Ax(pub CFRetained<AXUIElement>);
// The system lets any thread ask, and keeps count of who holds an element safely.
unsafe impl Send for Ax {}
unsafe impl Sync for Ax {}

/// Has the person allowed starfall to see and use other programs?
pub fn allowed() -> bool {
    unsafe { AXIsProcessTrusted() }
}

/// Everything asked for in one go, in the same order.
pub struct Facts(Vec<CFRetained<CFType>>);

impl Facts {
    pub fn get(&self, i: usize) -> Option<&CFType> {
        // What it does not have comes back as an error in its place.
        let fact = self.0.get(i)?;
        let missing = fact.downcast_ref::<AXValue>().is_some_and(|v| unsafe { v.r#type() } == AXValueType::AXError);
        (!missing).then_some(&**fact)
    }
    pub fn text(&self, i: usize) -> String {
        self.get(i).and_then(text).unwrap_or_default()
    }
    pub fn yes(&self, i: usize) -> Option<bool> {
        self.get(i).and_then(yes)
    }
    pub fn rect(&self, place: usize, size: usize) -> Option<Rect> {
        rect(self.get(place)?, self.get(size)?)
    }
}

pub fn text(v: &CFType) -> Option<String> {
    if let Some(s) = v.downcast_ref::<CFString>() {
        return Some(s.to_string());
    }
    if let Some(n) = v.downcast_ref::<CFNumber>() {
        let n = n.as_f64()?;
        return Some(((n * 100.0).round() / 100.0).to_string());
    }
    v.downcast_ref::<CFURL>().map(|u| u.string().to_string())
}

pub fn yes(v: &CFType) -> Option<bool> {
    let number = || v.downcast_ref::<CFNumber>().and_then(|n| n.as_i64()).map(|n| n == 1);
    v.downcast_ref::<CFBoolean>().map(|b| b.as_bool()).or_else(number)
}

fn rect(place: &CFType, size: &CFType) -> Option<Rect> {
    let (mut origin, mut extent) = (CGPoint::default(), CGSize::default());
    let (place, size) = (place.downcast_ref::<AXValue>()?, size.downcast_ref::<AXValue>()?);
    let got = unsafe {
        place.value(AXValueType::CGPoint, NonNull::from(&mut origin).cast())
            && size.value(AXValueType::CGSize, NonNull::from(&mut extent).cast())
    };
    got.then(|| CGRect { origin, size: extent }.into())
}

/// The elements in a list of them.
pub fn elements(v: &CFType) -> Vec<Ax> {
    let Some(list) = v.downcast_ref::<CFArray>() else { return vec![] };
    // Everything in these lists is an object of the system, so it can be asked what it is.
    let list = unsafe { CFRetained::cast_unchecked::<CFArray<CFType>>(list.retain()) };
    list.iter().filter_map(|e| e.downcast::<AXUIElement>().ok().map(Ax)).collect()
}

/// The names to ask for, ready to be sent.
pub struct Names(CFRetained<CFArray<CFString>>);
unsafe impl Send for Names {}
unsafe impl Sync for Names {}

impl Names {
    pub fn new(names: &[&'static str]) -> Names {
        let names: Vec<_> = names.iter().map(|n| CFString::from_static_str(n)).collect();
        Names(CFArray::from_retained_objects(&names))
    }
}

impl Ax {
    pub fn program(pid: u32) -> Ax {
        Ax(unsafe { AXUIElement::new_application(pid as i32) })
