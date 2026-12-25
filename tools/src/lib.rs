use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;

pub fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}
