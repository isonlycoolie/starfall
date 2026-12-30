//! How a Mac describes what is in a program: elements, each with attributes that have a name.
//! Asking one that does not exist, or no longer, gives nothing.
use super::{main_thread, Point, Rect};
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

#[repr(C)]
#[derive(Default)]
struct Serial([u32; 2]);

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    /// Old, but the only way that any thread may use and that knows it at once.
    fn GetFrontProcess(serial: *mut Serial) -> i16;
    fn GetProcessPID(serial: *const Serial, pid: *mut i32) -> i32;
}

/// The number of the program in front, from the system itself and not from that program.
pub fn front_program() -> Option<u32> {
    let (mut serial, mut pid) = (Serial::default(), 0);
    let told = unsafe { GetFrontProcess(&mut serial) == 0 && GetProcessPID(&serial, &mut pid) == 0 };
    told.then_some(pid).filter(|pid| *pid > 0).map(|pid| pid as u32)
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

/// A place and a size in one.
pub fn area(v: &CFType) -> Option<Rect> {
    let mut found = CGRect::default();
    let v = v.downcast_ref::<AXValue>()?;
    unsafe { v.value(AXValueType::CGRect, NonNull::from(&mut found).cast()) }.then(|| found.into())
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
    }
    /// A program that does not answer must not hold us up.
    pub fn be_patient() {
        Ax::everything();
    }
    /// The program that has the keyboard, or nothing if that is us.
    ///
    /// Never ask the system as a whole for this: when we are in front, it lets our own window answer on the thread
    /// that asks, while the first thread may be changing that window, and starfall ends.
    pub fn in_front() -> Option<Ax> {
        front_program().filter(|pid| *pid != std::process::id()).map(Ax::program)
    }
    /// What lies under a point, of whatever program. If it is ours, only the first thread may be asked.
    pub fn under(p: Point) -> Option<Ax> {
        let mut found = None;
        main_thread::if_it_runs(|| found = Ax::everything().at(p));
        found
    }
    fn everything() -> Ax {
        static PATIENCE: Once = Once::new();
        let all = unsafe { AXUIElement::new_system_wide() };
        // Set here, it counts for all of them.
        PATIENCE.call_once(|| {
            unsafe { all.set_messaging_timeout(2.0) };
        });
        Ax(all)
    }
    pub fn ask(&self, name: &str) -> Result<CFRetained<CFType>, AXError> {
        let mut v: *const CFType = std::ptr::null();
        let e = unsafe { self.0.copy_attribute_value(&CFString::from_str(name), NonNull::from(&mut v)) };
        match NonNull::new(v.cast_mut()) {
            Some(v) if e == AXError::Success => Ok(unsafe { CFRetained::from_raw(v) }),
            _ => Err(e),
        }
    }
    pub fn get(&self, name: &str) -> Option<CFRetained<CFType>> {
        self.ask(name).ok()
    }
    pub fn facts(&self, names: &Names) -> Option<Facts> {
        let mut v: *const CFArray = std::ptr::null();
        let how = AXCopyMultipleAttributeOptions(0);
        // The list holds names of any kind as far as the system is concerned.
        let wanted = unsafe { CFRetained::cast_unchecked::<CFArray>(names.0.clone()) };
        let e = unsafe { self.0.copy_multiple_attribute_values(&wanted, how, NonNull::from(&mut v)) };
        let v = NonNull::new(v.cast_mut()).filter(|_| e == AXError::Success)?;
        let list = unsafe { CFRetained::cast_unchecked::<CFArray<CFType>>(CFRetained::from_raw(v)) };
        Some(Facts(list.iter().collect()))
    }
    pub fn text(&self, name: &str) -> String {
        self.get(name).and_then(|v| text(&v)).unwrap_or_default()
    }
    pub fn yes(&self, name: &str) -> Option<bool> {
        self.get(name).and_then(|v| yes(&v))
    }
    pub fn rect(&self) -> Option<Rect> {
        rect(&*self.get("AXPosition")?, &*self.get("AXSize")?)
    }
    pub fn one(&self, name: &str) -> Option<Ax> {
        self.get(name)?.downcast::<AXUIElement>().ok().map(Ax)
    }
    pub fn many(&self, name: &str) -> Vec<Ax> {
        self.get(name).map(|v| elements(&v)).unwrap_or_default()
    }
    pub fn children(&self) -> Vec<Ax> {
        self.many("AXChildren")
    }
    pub fn parent(&self) -> Option<Ax> {
        self.one("AXParent")
    }
    pub fn role(&self) -> String {
        self.text("AXRole")
    }
    /// Answers about a part of it, such as a piece of its text.
    pub fn ask_about(&self, name: &str, part: &CFType) -> Option<CFRetained<CFType>> {
        let mut v: *const CFType = std::ptr::null();
        let name = CFString::from_str(name);
        let e = unsafe { self.0.copy_parameterized_attribute_value(&name, part, NonNull::from(&mut v)) };
        let v = NonNull::new(v.cast_mut()).filter(|_| e == AXError::Success)?;
        Some(unsafe { CFRetained::from_raw(v) })
    }
    pub fn all_about(&self, name: &str, part: &CFType) -> Vec<Ax> {
        self.ask_about(name, part).map(|v| elements(&v)).unwrap_or_default()
    }
    pub fn set(&self, name: &str, v: &CFType) -> bool {
        unsafe { self.0.set_attribute_value(&CFString::from_str(name), v) == AXError::Success }
    }
    pub fn can_set(&self, name: &str) -> bool {
        let mut can = 0u8;
        let e = unsafe { self.0.is_attribute_settable(&CFString::from_str(name), NonNull::from(&mut can)) };
        e == AXError::Success && can != 0
    }
    pub fn perform(&self, action: &str) -> bool {
        unsafe { self.0.perform_action(&CFString::from_str(action)) == AXError::Success }
    }
    pub fn at(&self, p: Point) -> Option<Ax> {
        let mut v: *const AXUIElement = std::ptr::null();
        let e = unsafe { self.0.copy_element_at_position(p.x as f32 + 0.5, p.y as f32 + 0.5, NonNull::from(&mut v)) };
        let v = NonNull::new(v.cast_mut()).filter(|_| e == AXError::Success)?;
        Some(Ax(unsafe { CFRetained::from_raw(v) }))
    }
    pub fn pid(&self) -> u32 {
        let mut pid = 0;
        unsafe { self.0.pid(NonNull::from(&mut pid)) };
        pid.max(0) as u32
    }
    pub fn window(&self) -> Option<u32> {
        let mut w = 0;
        let e = unsafe { _AXUIElementGetWindow(&self.0, &mut w) };
        (e == AXError::Success && w != 0).then_some(w)
    }
}
