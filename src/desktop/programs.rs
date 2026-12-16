//! Every program installed here, from Windows' own list.
use windows::core::PCWSTR;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone)]
pub struct Program {
    pub name: String,
    id: String,
}

pub fn programs() -> Vec<Program> {
    let mut found = vec![];
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED); // harmless when already done
        let folder = SHGetKnownFolderItem::<IShellItem>(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None);
        let Ok(list) = folder.and_then(|f| f.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems)) else {
            return found;
        };
        loop {
            let mut one = [None];
            if list.Next(&mut one, None).is_err() {
                break;
            }
            let Some(item) = one[0].take() else { break };
            let (name, id) = (text(&item, SIGDN_NORMALDISPLAY), text(&item, SIGDN_PARENTRELATIVEPARSING));
            // Links to web pages and uninstallers are in the list too.
            if !name.is_empty() && !name.to_lowercase().contains("uninstall") && !id.starts_with("http") {
                found.push(Program { name, id })
            }
        }
    }
    found
}

unsafe fn text(item: &IShellItem, form: SIGDN) -> String {
    let Ok(p) = item.GetDisplayName(form) else { return String::new() };
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0 as *const _));
    s
}

pub fn launch(p: &Program) -> Result<(), String> {
    let path: Vec<u16> = format!("shell:AppsFolder\\{}\0", p.id).encode_utf16().collect();
    let started = unsafe {
        let _ = AllowSetForegroundWindow(ASFW_ANY);
        ShellExecuteW(None, None, PCWSTR(path.as_ptr()), None, None, SW_SHOWNORMAL).0 as isize
    };
    // Windows answers with a number above 32 when it worked.
    if started > 32 {
        Ok(())
    } else {
        Err(format!("Windows could not start {}", p.name))
    }
}
