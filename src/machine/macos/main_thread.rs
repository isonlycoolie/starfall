//! Windows on a Mac belong to the first thread; everybody else asks it.
use dispatch2::DispatchQueue;
use objc2::MainThreadMarker;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

/// It takes work. In a program without windows it never does, and who waits for it waits for ever.
static RUNS: AtomicBool = AtomicBool::new(false);

pub fn runs() {
    RUNS.store(true, SeqCst)
}

/// Does it there as soon as that thread has time.
pub fn soon(work: impl FnOnce(MainThreadMarker) + Send + 'static) {
    DispatchQueue::main().exec_async(move || work(MainThreadMarker::new().expect("the first thread")))
}

/// Does it there and waits for it.
pub fn now(work: impl FnOnce(MainThreadMarker) + Send) {
    match MainThreadMarker::new() {
        Some(here) => work(here),
        None => DispatchQueue::main().exec_sync(move || work(MainThreadMarker::new().expect("the first thread"))),
    }
}

/// Does it there and waits for it, or here in a program without windows.
pub fn if_it_runs(work: impl FnOnce() + Send) {
    if RUNS.load(SeqCst) {
        now(|_| work())
    } else {
        work()
    }
}
