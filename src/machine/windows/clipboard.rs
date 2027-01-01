//! Only whether something was copied, never what.
use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;

/// Another number each time something is copied.
pub fn changes() -> u64 {
    unsafe { GetClipboardSequenceNumber() as u64 }
}
