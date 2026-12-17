//! What a person has to allow on a Mac before starfall can work, each asked for by its own name.
use super::ax;
use super::run::show_page;
use crate::machine::Permission;
use objc2_application_services::{kAXTrustedCheckOptionPrompt, AXIsProcessTrustedWithOptions};
use objc2_core_foundation::{CFBoolean, CFDictionary, CFString};
use objc2_core_graphics::{CGPreflightScreenCaptureAccess, CGRequestScreenCaptureAccess};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Answer {
    Yes,
    No,
    NotAsked,
}

pub const ALL: &[Permission] = &[
    Permission {
        name: "Accessibility",
        why: "To see the controls in your windows and use the pointer and keyboard.",
        needed: true,
        given: ax::allowed,
        ask: ask_for_control,
    },
    Permission {
        name: "Microphone",
        why: "To hear you. Everything you say stays on this Mac.",
        needed: false,
        given: || microphone::answer() == Answer::Yes,
        ask: microphone::ask,
    },
    Permission {
        name: "Screen Recording",
        why: "Only for a picture of one window, when words are not enough.",
        needed: false,
        given: || CGPreflightScreenCaptureAccess(),
        ask: ask_for_pictures,
    },
];

/// Where the person lets programs hear them.
pub fn show_microphone() {
    show_page(&format!("{SETTINGS}Microphone"))
}

/// Where the microphone is chosen.
pub fn show_sound() {
    show_page("x-apple.systempreferences:com.apple.Sound-Settings.extension")
}

const SETTINGS: &str = "x-apple.systempreferences:com.apple.preference.security?Privacy_";

fn ask_for_control() {
    // The first time this makes the system add starfall to the list the person then sees.
    let options = unsafe {
        CFDictionary::<CFString, CFBoolean>::from_slices(&[kAXTrustedCheckOptionPrompt], &[CFBoolean::new(true)])
    };
    if !unsafe { AXIsProcessTrustedWithOptions(Some(options.as_ref())) } {
        show_page(&format!("{SETTINGS}Accessibility"))
    }
}

fn ask_for_pictures() {
    if !CGRequestScreenCaptureAccess() {
        show_page(&format!("{SETTINGS}ScreenCapture"))
    }
}

pub mod microphone {
    use super::{show_page, Answer, SETTINGS};
    use block2::RcBlock;
    use objc2::runtime::Bool;
    use objc2::{class, msg_send};
    use objc2_foundation::NSString;
    use std::time::Duration;

    #[link(name = "AVFoundation", kind = "framework")]
    extern "C" {
        static AVMediaTypeAudio: &'static NSString;
    }

    pub fn answer() -> Answer {
        let n: isize = unsafe { msg_send![class!(AVCaptureDevice), authorizationStatusForMediaType: AVMediaTypeAudio] };
        match n {
            0 => Answer::NotAsked,
            3 => Answer::Yes,
            _ => Answer::No,
        }
    }
    fn request() {
        let nothing = RcBlock::new(|_: Bool| {});
        let _: () = unsafe {
            msg_send![class!(AVCaptureDevice), requestAccessForMediaType: AVMediaTypeAudio, completionHandler: &*nothing]
        };
    }
    /// The system asks only once; after that it is changed in the settings.
    pub fn ask() {
        match answer() {
            Answer::NotAsked => request(),
            _ => show_page(&format!("{SETTINGS}Microphone")),
        }
    }
    pub fn ask_and_wait() -> Answer {
        if answer() == Answer::NotAsked {
            request();
            while answer() == Answer::NotAsked {
                std::thread::sleep(Duration::from_millis(100))
            }
        }
        answer()
    }
}
