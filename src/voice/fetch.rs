//! The voice files are big, so they come only when someone wants to speak, once, and are checked.
use crate::net::agent;
use std::ffi::c_void;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const FROM: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download";
/// Where each is, how big it is, and what it must add up to.
const FILES: [(&str, u64, &str); 3] = [
    (
        "v2.0.4/sherpa-onnx-v2.0.4-win-x64-shared-MT-Release-no-tts-lib.tar.bz2",
        8_477_986,
        "cb82aa455d4058ab68b64ba0db79f35aabc407c93b679608116555ea1b6a18ae",
    ),
    (
        "asr-models/sherpa-onnx-nemo-parakeet_tdt_transducer_110m-en-36000-int8.tar.bz2",
        108_035_095,
        "f628312e9fdf8686374cb01a69425c41732529d540860311f16f37cbc32cfe9b",
    ),
    ("asr-models/silero_vad.onnx", 643_854, "9e2449e1087496d8d4caba907f23e0bd3f78d91fa552479bb9c23ac09cbb1fd6"),
];
pub const MEGABYTES: u64 = 117;
/// What is used of them.
const NEEDED: [&str; 7] = [
    "sherpa-onnx-c-api.dll",
    "onnxruntime.dll",
    "encoder.int8.onnx",
    "decoder.int8.onnx",
    "joiner.int8.onnx",
    "tokens.txt",
    "silero_vad.onnx",
];
const NO_WINDOW: u32 = 0x0800_0000;

fn home() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("starfall"))
}
/// Where they are, if they are all there: beside the program, or fetched earlier.
pub fn folder() -> Option<PathBuf> {
    let beside = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("voice")));
    [beside, home().map(|h| h.join("voice"))].into_iter().flatten().find(|f| NEEDED.iter().all(|n| f.join(n).is_file()))
}
pub fn ready() -> bool {
    folder().is_some()
}

windows::core::link!("bcrypt.dll" "system" fn BCryptHash(algorithm: *const c_void, secret: *const u8, length: u32, input: *const u8, size: u32, out: *mut u8, room: u32) -> i32);
const SHA256: *const c_void = 0x41 as _;

fn sum(bytes: &[u8]) -> String {
    let mut out = [0u8; 32];
    unsafe { BCryptHash(SHA256, std::ptr::null(), 0, bytes.as_ptr(), bytes.len() as u32, out.as_mut_ptr(), 32) };
    out.iter().map(|b| format!("{b:02x}")).collect()
}

/// Puts what is needed from `from` and below straight into `to`.
fn gather(from: &Path, to: &Path) -> std::io::Result<()> {
    for entry in fs::read_dir(from)?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            gather(&path, to)?
        } else if NEEDED.iter().any(|n| entry.file_name() == *n) {
            fs::rename(&path, to.join(entry.file_name()))?
        }
    }
    Ok(())
}

/// Tells how many megabytes are there, again and again.
pub fn fetch(tell: &dyn Fn(u64)) -> Result<(), String> {
    let home = home().ok_or("there is no place to keep the voice files")?;
    let (parts, new) = (home.join("voice-parts"), home.join("voice-new"));
    let disk = |e: std::io::Error| format!("the voice files could not be saved: {e}");
    let _ = fs::remove_dir_all(&parts);
    let _ = fs::remove_dir_all(&new);
    fs::create_dir_all(&parts).and_then(|_| fs::create_dir_all(&new)).map_err(disk)?;
    let mut got = 0;
    for (path, size, right) in FILES {
        let mut r = agent().get(format!("{FROM}/{path}")).call().map_err(|e| format!("the download failed: {e}"))?;
        if !r.status().is_success() {
            return Err(format!("the download failed: {}", r.status()));
        }
        let mut body = r.body_mut().as_reader();
        let (mut bytes, mut piece) = (Vec::with_capacity(size as usize), vec![0; 256 * 1024]);
        loop {
            let n = body.read(&mut piece).map_err(|e| format!("the download broke off: {e}"))?;
            if n == 0 {
                break;
            }
            bytes.extend_from_slice(&piece[..n]);
            got += n as u64;
            tell(got / 1_000_000)
        }
        if sum(&bytes) != right {
            return Err("what was downloaded is damaged. Try again.".into());
        }
        let file = parts.join(path.rsplit('/').next().unwrap_or(path));
        File::create(&file).and_then(|mut f| f.write_all(&bytes)).map_err(disk)?;
        if path.ends_with(".tar.bz2") {
            let tar = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join("System32/tar.exe");
            let done =
                Command::new(tar).arg("-xjf").arg(&file).arg("-C").arg(&parts).creation_flags(NO_WINDOW).status();
            if !done.map_err(disk)?.success() {
                return Err("the voice files could not be unpacked".into());
            }
        }
    }
    gather(&parts, &new).map_err(disk)?;
    let _ = fs::remove_dir_all(home.join("voice"));
    fs::rename(&new, home.join("voice")).map_err(disk)?;
    let _ = fs::remove_dir_all(&parts);
    if ready() {
        Ok(())
    } else {
        Err("the voice files are not complete".into())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sums_are_the_usual_ones() {
        assert_eq!(super::sum(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
    /// Downloads for real.
    #[test]
    #[ignore]
    fn everything_arrives() {
        super::fetch(&|_| ()).unwrap();
        assert!(super::ready());
    }
}
