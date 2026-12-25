//! Loads the DLL as Diablo IV does and calls it as told on stdin, one command a line; answers each with a line.

use std::error::Error;
use std::ffi::CStr;
use std::io::{self, BufRead};
use std::os::windows::ffi::OsStrExt;
use std::time::Duration;
use std::{env, mem, thread};

use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

type Say = unsafe extern "system" fn(*const u16) -> bool;
type Ask = unsafe extern "system" fn() -> bool;
type Export = unsafe extern "system" fn() -> isize;

fn main() -> Result<(), Box<dyn Error>> {
    let dll: Vec<u16> = env::args_os().nth(1).ok_or("usage: fake-game <dll>")?.encode_wide().chain([0]).collect();
    // SAFETY: `dll` is NUL-terminated.
    let module = unsafe { LoadLibraryW(dll.as_ptr()) };
    if module.is_null() {
        return Err(io::Error::last_os_error().into());
    }
    // SAFETY: the exports have these signatures.
    let (say, braille, stop, is_running) = unsafe {
        (
            mem::transmute::<Export, Say>(export(module, c"SA_SayW")?),
            mem::transmute::<Export, Say>(export(module, c"SA_BrlShowTextW")?),
            mem::transmute::<Export, Ask>(export(module, c"SA_StopAudio")?),
            mem::transmute::<Export, Ask>(export(module, c"SA_IsRunning")?),
        )
    };
    for line in io::stdin().lock().lines() {
        let line = line?;
        let (command, text) = line.split_once(' ').unwrap_or((&line, ""));
        // SAFETY: the texts are NUL-terminated; nothing is called after `unload`.
        let done = unsafe {
            match command {
                "running" => is_running(),
                "say" => say(wide(text).as_ptr()),
                "braille" => braille(wide(text).as_ptr()),
                "stop" => stop(),
                "threads" => say_from_threads(say),
                "unload" => {
                    FreeLibrary(module);
                    // long enough for the writer thread to run again
                    thread::sleep(Duration::from_millis(600));
                    true
                }
                _ => return Err(format!("no command {command}").into()),
            }
        };
        println!("{done}");
    }
    Ok(())
}

fn export(module: HMODULE, name: &CStr) -> Result<Export, String> {
    // SAFETY: `module` is loaded; `name` is NUL-terminated.
    unsafe { GetProcAddress(module, name.as_ptr().cast()) }.ok_or_else(|| format!("no export {name:?}"))
}

fn wide(text: &str) -> Vec<u16> {
    text.replace("\\n", "\n").encode_utf16().chain([0]).collect()
}

fn say_from_threads(say: Say) -> bool {
    thread::scope(|s| {
        for t in 0..4 {
            s.spawn(move || {
                for i in 0..5000 {
                    // SAFETY: the text is NUL-terminated; the DLL is loaded.
                    unsafe { say(wide(&format!("thread {t} line {i}")).as_ptr()) };
                }
            });
        }
    });
    true
}
