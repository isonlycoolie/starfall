//! Starting other programs.
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::{RegGetValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SW_SHOWNORMAL};

/// Where programs are found by name. One that was installed while we run is only in what Windows keeps of it.
pub fn path() -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> =
        std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    let of_all = w!(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment");
    for (root, key) in [(HKEY_CURRENT_USER, w!("Environment")), (HKEY_LOCAL_MACHINE, of_all)] {
        let kept = registered(root, key, w!("Path")).unwrap_or_default();
        all.extend(std::env::split_paths(&kept).filter(|p| !p.as_os_str().is_empty()))
    }
    all.dedup();
    all
}

/// A text from the registry, with the %NAMES% in it filled in.
pub(super) fn registered(root: HKEY, key: PCWSTR, name: PCWSTR) -> Option<String> {
    let mut size = 0;
    unsafe { RegGetValueW(root, key, name, RRF_RT_REG_SZ, None, None, Some(&mut size)) }.ok().ok()?;
    let mut text = vec![0u16; size as usize / 2 + 1];
    let to = Some(text.as_mut_ptr().cast());
    unsafe { RegGetValueW(root, key, name, RRF_RT_REG_SZ, None, to, Some(&mut size)) }.ok().ok()?;
    let long = text.iter().position(|c| *c == 0).unwrap_or(text.len());
    Some(String::from_utf16_lossy(&text[..long]))
}

/// Where programs keep what they remember about a person.
pub fn keeps() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(PathBuf::from)
}

/// How much more memory programs may use, in MB.
pub fn free_memory() -> u64 {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let known = unsafe { GlobalMemoryStatusEx(&mut m) }.is_ok();
    if known {
        m.ullAvailPageFile >> 20
    } else {
        u64::MAX
    }
}

/// It will not open a console window.
pub fn quietly(command: &mut Command) -> &mut Command {
    command.creation_flags(CREATE_NO_WINDOW.0)
}

/// Lets the person point at a program. Waits until they did, or chose not to.
pub fn choose_program(title: &str) -> Option<PathBuf> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let ask: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let kind = COMDLG_FILTERSPEC { pszName: w!("Programs"), pszSpec: w!("*.exe") };
        ask.SetFileTypes(&[kind]).ok()?;
        ask.SetTitle(&HSTRING::from(title)).ok()?;
        ask.SetOptions(ask.GetOptions().ok()? | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM).ok()?;
        ask.Show(Some(GetForegroundWindow())).ok()?;
        let name = ask.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = name.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(name.0.cast()));
        path
    }
}

/// Where the person wants to keep something, beginning with this name and ending with this. Waits until they said so,
/// or chose not to.
pub fn choose_place(name: &str, end: &str) -> Option<PathBuf> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let ask: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let (kind, all) = (HSTRING::from(end.to_uppercase()), HSTRING::from(format!("*.{end}")));
        let kind = COMDLG_FILTERSPEC { pszName: PCWSTR(kind.as_ptr()), pszSpec: PCWSTR(all.as_ptr()) };
        ask.SetFileTypes(&[kind]).ok()?;
        ask.SetDefaultExtension(&HSTRING::from(end)).ok()?;
        ask.SetFileName(&HSTRING::from(name)).ok()?;
        ask.SetOptions(ask.GetOptions().ok()? | FOS_OVERWRITEPROMPT | FOS_FORCEFILESYSTEM).ok()?;
        ask.Show(Some(GetForegroundWindow())).ok()?;
        let name = ask.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = name.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(name.0.cast()));
        path
    }
}

/// Shows a page in the person's own browser.
pub fn show_page(address: &str) {
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(address), None, None, SW_SHOWNORMAL) };
}
