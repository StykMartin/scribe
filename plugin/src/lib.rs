mod host;
mod log;

use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::slice;

use scribe_core::marker::Marker;
use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::SystemServices::{DLL_PROCESS_ATTACH, DLL_PROCESS_DETACH};
use windows_sys::core::BOOL;

/// A panic must not reach the game: crossing `extern "system"` would abort it.
fn contained(f: impl FnOnce()) {
    drop(catch_unwind(AssertUnwindSafe(f)));
}

/// # Safety
/// `s` must point to a NUL-terminated UTF-16 string that outlives the call.
const unsafe fn utf16<'a>(s: *const u16) -> &'a [u16] {
    let mut len = 0;
    // SAFETY: readable up to the NUL.
    while unsafe { *s.add(len) } != 0 {
        len += 1;
    }
    // SAFETY: the `len` units were just read.
    unsafe { slice::from_raw_parts(s, len) }
}

#[unsafe(no_mangle)]
extern "system" fn DllMain(_module: HMODULE, reason: u32, _reserved: *mut c_void) -> BOOL {
    contained(|| match reason {
        DLL_PROCESS_ATTACH => log::attach(),
        DLL_PROCESS_DETACH => log::detach(),
        _ => {}
    });
    1
}

/// # Safety
/// `text` must be null or a NUL-terminated UTF-16 string.
#[unsafe(no_mangle)]
unsafe extern "system" fn SA_SayW(text: *const u16) -> bool {
    if !text.is_null() {
        // SAFETY: this function's contract.
        contained(|| log::enqueue_text(unsafe { utf16(text) }));
    }
    true
}

/// # Safety
/// As [`SA_SayW`].
#[unsafe(no_mangle)]
unsafe extern "system" fn SA_BrlShowTextW(text: *const u16) -> bool {
    if !text.is_null() {
        // SAFETY: this function's contract.
        contained(|| log::enqueue_marker(Marker::Braille(unsafe { utf16(text) })));
    }
    true
}

#[unsafe(no_mangle)]
extern "system" fn SA_StopAudio() -> bool {
    contained(|| log::enqueue_marker(Marker::Stop));
    true
}

#[unsafe(no_mangle)]
const extern "system" fn SA_IsRunning() -> bool {
    true
}
