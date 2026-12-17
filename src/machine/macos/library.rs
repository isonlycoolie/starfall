//! Code that is loaded only when it is needed.
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::path::Path;

extern "C" {
    fn dlopen(file: *const c_char, how: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}
const AT_ONCE: c_int = 2;

/// What the recogniser's library is called here.
pub const VOICE: &str = "libsherpa-onnx-c-api.dylib";

/// Where the voice is, seen from the folders above the program: inside the app, or beside it while it is developed.
pub const PLACES: &[&str] = &["voice", "Resources/voice"];

pub struct Library(*mut c_void);

impl Library {
    /// It finds its neighbours in its own folder.
    pub fn open(file: &Path) -> Result<Library, String> {
        let file = CString::new(file.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        let library = unsafe { dlopen(file.as_ptr(), AT_ONCE) };
        if library.is_null() {
            return Err(unsafe { CStr::from_ptr(dlerror()) }.to_string_lossy().into());
        }
        Ok(Library(library))
    }
    pub fn symbol(&self, name: &CStr) -> Option<*const c_void> {
        let found = unsafe { dlsym(self.0, name.as_ptr()) };
        (!found.is_null()).then_some(found.cast_const())
    }
}
