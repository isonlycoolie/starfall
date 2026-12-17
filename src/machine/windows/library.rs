//! Code that is loaded only when it is needed.
use std::ffi::{c_void, CStr};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use windows::core::{PCSTR, PCWSTR};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_WITH_ALTERED_SEARCH_PATH};

/// What the recogniser's library is called here.
pub const VOICE: &str = "sherpa-onnx-c-api.dll";

/// Where the voice is, seen from the folders above the program.
pub const PLACES: &[&str] = &["voice"];

pub struct Library(HMODULE);

impl Library {
    /// Its neighbours must come from the same folder: Windows has an older one of the same name.
    pub fn open(file: &Path) -> Result<Library, String> {
        let file: Vec<u16> = file.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let module = unsafe { LoadLibraryExW(PCWSTR(file.as_ptr()), None, LOAD_WITH_ALTERED_SEARCH_PATH) };
        module.map(Library).map_err(|e| e.to_string())
    }
    pub fn symbol(&self, name: &CStr) -> Option<*const c_void> {
        unsafe { GetProcAddress(self.0, PCSTR(name.as_ptr().cast())) }.map(|f| f as *const c_void)
    }
}
