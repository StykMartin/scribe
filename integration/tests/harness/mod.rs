#![allow(dead_code, clippy::unwrap_used, reason = "each test file uses a part; a failed step fails the test")]

use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Write};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};
use std::{env, fs, path, ptr, slice, thread};

use windows_sys::Win32::Security::WinTrust::{
    WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO, WTD_CHOICE_FILE,
    WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE, WinVerifyTrust,
};
use windows_sys::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};

pub fn dll() -> PathBuf {
    path::absolute(env::var_os("SCRIBE_DLL").expect("run these with cargo xtask integration")).unwrap()
}

/// An empty folder of the test's own.
pub fn folder(test: &str) -> PathBuf {
    let dir = path::absolute(env!("CARGO_TARGET_TMPDIR")).unwrap().join(test);
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    dir
}

pub fn wait_until(what: &str, done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(10), "waited 10 s until {what}");
        thread::sleep(Duration::from_millis(20));
    }
}

/// A fake game with the DLL loaded.
pub struct Game {
    process: Child,
    commands: ChildStdin,
    answers: BufReader<ChildStdout>,
}

impl Game {
    /// `local_app_data`: where the DLL finds the `scribe` folder.
    pub fn start(local_app_data: &Path) -> Self {
        let mut process = Command::new(path::absolute(env!("CARGO_BIN_EXE_fake-game")).unwrap())
            .arg(dll())
            .env("LOCALAPPDATA", local_app_data)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let commands = process.stdin.take().unwrap();
        let answers = BufReader::new(process.stdout.take().unwrap());
        let mut game = Self { process, commands, answers };
        game.call("running");
        game
    }

    fn call(&mut self, command: &str) {
        writeln!(self.commands, "{}", command.replace('\n', "\\n")).unwrap();
        let mut answer = String::new();
        self.answers.read_line(&mut answer).unwrap();
        assert_eq!(answer.trim_end(), "true", "{command}");
    }

    pub fn say(&mut self, text: &str) {
        self.call(&format!("say {text}"));
    }

    pub fn braille(&mut self, text: &str) {
        self.call(&format!("braille {text}"));
    }

    pub fn stop(&mut self) {
        self.call("stop");
    }

    /// 4 threads say 5000 lines each, `thread <t> line <i>`.
    pub fn say_from_threads(&mut self) {
        self.call("threads");
    }

    /// What the game does when the screen reader is switched off.
    pub fn unload(&mut self) {
        self.call("unload");
    }

    pub fn quit(self) {
        let Self { mut process, commands, .. } = self;
        drop(commands);
        assert!(process.wait().unwrap().success());
    }
}

pub struct Line {
    pub stamp: String,
    pub text: String,
}

/// The lines of every day log in `dir`; each must be in the file of its own date.
pub fn log(dir: &Path) -> Vec<Line> {
    let mut days: Vec<PathBuf> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    days.sort();
    let mut lines = Vec::new();
    for day in days {
        let name = day.file_stem().unwrap().to_str().unwrap().to_owned();
        for line in fs::read_to_string(&day).unwrap().split_terminator('\n') {
            let (stamp, text) = line.split_once('\t').unwrap();
            assert_eq!(stamp.split(' ').next(), Some(name.as_str()), "the file of the line's date");
            lines.push(Line { stamp: stamp.into(), text: text.into() });
        }
    }
    lines
}

/// Without the `@@SCRIBE` line, which can come anywhere after the first.
pub fn texts(dir: &Path) -> Vec<String> {
    log(dir).into_iter().map(|l| l.text).filter(|t| !t.starts_with("@@SCRIBE ")).collect()
}

#[expect(clippy::cast_possible_truncation, reason = "a struct is never that large")]
const fn size<T>() -> u32 {
    size_of::<T>() as u32
}

fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

/// The version in the file's properties.
pub fn product_version(dll: &Path) -> String {
    let (path, key) = (wide(dll), wide(r"\StringFileInfo\040904b0\ProductVersion"));
    let (mut value, mut len) = (ptr::null_mut(), 0);
    // SAFETY: `path` and `key` are NUL-terminated; `info` has the size asked for and outlives `value`, which points
    // to `len` units in it.
    unsafe {
        let mut info = vec![0u8; GetFileVersionInfoSizeW(path.as_ptr(), ptr::null_mut()) as usize];
        let size = u32::try_from(info.len()).unwrap();
        assert_ne!(GetFileVersionInfoW(path.as_ptr(), 0, size, info.as_mut_ptr().cast()), 0, "no version");
        assert_ne!(VerQueryValueW(info.as_ptr().cast(), key.as_ptr(), &raw mut value, &raw mut len), 0, "no version");
        String::from_utf16_lossy(slice::from_raw_parts(value.cast(), len as usize)).trim_end_matches('\0').into()
    }
}

/// `WinVerifyTrust`'s status: 0 for a valid signature by a trusted certificate.
pub fn trust_status(dll: &Path) -> i32 {
    let path = wide(dll.as_os_str());
    let mut file = WINTRUST_FILE_INFO {
        cbStruct: size::<WINTRUST_FILE_INFO>(),
        pcwszFilePath: path.as_ptr(),
        ..Default::default()
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size::<WINTRUST_DATA>(),
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &raw mut file },
        dwStateAction: WTD_STATEACTION_VERIFY,
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: `data`, `file` and `path` outlive both calls.
    unsafe {
        let status = WinVerifyTrust(ptr::null_mut(), &raw mut action, (&raw mut data).cast());
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(ptr::null_mut(), &raw mut action, (&raw mut data).cast());
        status
    }
}
