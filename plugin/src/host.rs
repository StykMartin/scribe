use std::env;
use std::ffi::{OsString, c_void};
use std::os::windows::ffi::OsStrExt;
use std::{ptr, slice};

use scribe_core::line::{self, Stamp};
use windows_sys::Win32::Foundation::SYSTEMTIME;
use windows_sys::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

pub fn now() -> Stamp {
    let mut t = SYSTEMTIME::default();
    // SAFETY: fills the struct it is given.
    unsafe { GetLocalTime(&raw mut t) };
    Stamp {
        year: t.wYear,
        month: t.wMonth,
        day: t.wDay,
        hour: t.wHour,
        minute: t.wMinute,
        second: t.wSecond,
        millis: t.wMilliseconds,
    }
}

pub fn version() -> String {
    file_version().map_or_else(|| "unknown".into(), |v| line::dotted_version(&v))
}

fn file_version() -> Option<String> {
    let exe = with_nul(env::current_exe().ok()?);
    // SAFETY: `exe` is NUL-terminated.
    let size = unsafe { GetFileVersionInfoSizeW(exe.as_ptr(), ptr::null_mut()) };
    let mut info = vec![0u8; size as usize];
    // SAFETY: `exe` is NUL-terminated; `info` is writable for `size` bytes.
    if size == 0 || unsafe { GetFileVersionInfoW(exe.as_ptr(), 0, size, info.as_mut_ptr().cast()) } == 0 {
        return None;
    }
    let query = |key: &str| -> Option<&[u16]> {
        let key = with_nul(key);
        let (mut p, mut n): (*mut c_void, u32) = (ptr::null_mut(), 0);
        // SAFETY: `info` holds the version resource; on success `p` points into it.
        let ok = unsafe { VerQueryValueW(info.as_ptr().cast(), key.as_ptr(), &raw mut p, &raw mut n) } != 0;
        // SAFETY: `p` points to `n` units inside `info`, which outlives the slice.
        (ok && n > 0).then(|| unsafe { slice::from_raw_parts(p.cast(), n as usize) })
    };
    // this length is in bytes, unlike a string's
    let &[language, code_page, ..] = query("\\VarFileInfo\\Translation").filter(|t| t.len() >= 4)? else { return None };
    let v = query(&format!("\\StringFileInfo\\{language:04x}{code_page:04x}\\FileVersion"))?;
    Some(String::from_utf16_lossy(v.split(|&c| c == 0).next().unwrap_or(v)))
}

fn with_nul(s: impl Into<OsString>) -> Vec<u16> {
    s.into().encode_wide().chain([0]).collect()
}
