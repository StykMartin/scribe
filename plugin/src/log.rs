use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use std::{env, process, ptr, thread};

use scribe_core::batch::{self, Sink};
use scribe_core::line;
use scribe_core::marker::Marker;
use scribe_core::queue::{MAX_PENDING, Queue};
use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_PIN, GetModuleHandleExW,
};

use crate::{contained, host};

/// The game thread only queues: a write per line would stall its frame.
const FLUSH: Duration = Duration::from_millis(250);

static QUEUE: Mutex<Queue> = Mutex::new(Queue::new(MAX_PENDING));
static DIR: Mutex<PathBuf> = Mutex::new(PathBuf::new());

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

struct DayFiles<'a>(&'a Path);

impl Sink for DayFiles<'_> {
    fn append(&mut self, day: &str, lines: &[u8]) -> io::Result<()> {
        let path = self.0.join(format!("{day}.log"));
        let open = || OpenOptions::new().append(true).create(true).open(&path);
        let mut file = open().or_else(|e| {
            if e.kind() != ErrorKind::NotFound {
                return Err(e);
            }
            fs::create_dir(self.0)?;
            open()
        })?;
        file.write_all(lines)
    }
}

pub fn enqueue_text(text: &[u16]) {
    let at = host::now();
    let l = line::text(at, text);
    lock(&QUEUE).push(at, &l);
}

pub fn enqueue_marker(marker: Marker) {
    let at = host::now();
    let l = line::marker(at, marker);
    lock(&QUEUE).push(at, &l);
}

struct ErrorFile {
    path: PathBuf,
    failing: Option<bool>,
}

impl ErrorFile {
    fn update(&mut self, dir: &Path, result: &io::Result<()>) {
        if self.failing.replace(result.is_err()) == Some(result.is_err()) {
            return;
        }
        drop(match result {
            Ok(()) => fs::remove_file(&self.path),
            Err(e) => fs::write(
                &self.path,
                format!("{} scribe can't write its logs to {}\r\n{e}\r\n", host::now(), dir.display()),
            ),
        });
    }
}

fn flush(error: &mut ErrorFile) {
    let mut pending = lock(&QUEUE).take();
    if pending.is_empty() {
        return;
    }
    let dir = lock(&DIR).clone();
    let (done, result) = batch::write(&pending, &mut DayFiles(&dir));
    pending.drain(..done);
    lock(&QUEUE).restore(pending);
    error.update(&dir, &result);
}

fn writer(mut error: ErrorFile) {
    // not in DllMain: version.dll calls under the loader lock
    contained(|| enqueue_marker(Marker::Scribe { game: &host::version(), pid: process::id() }));
    loop {
        thread::sleep(FLUSH);
        contained(|| flush(&mut error));
    }
}

pub fn attach() {
    // pinned: the game unloads us when the screen reader is turned off, under the running writer thread
    let mut pinned: HMODULE = ptr::null_mut();
    // SAFETY: the address is inside this DLL.
    unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_PIN | GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
            attach as *const u16,
            &raw mut pinned,
        )
    };
    let dir = PathBuf::from(env::var_os("LOCALAPPDATA").unwrap_or_default()).join("scribe");
    drop(fs::create_dir(&dir));
    enqueue_marker(Marker::Connected);
    let error = ErrorFile { path: dir.join("error.txt"), failing: None };
    *lock(&DIR) = dir;
    drop(thread::Builder::new().spawn(|| writer(error)));
}

/// Must not block: the writer thread may have died holding a lock, and the game would hang on quit.
pub fn detach() {
    let Ok(mut queue) = QUEUE.try_lock() else { return };
    let at = host::now();
    queue.push(at, &line::marker(at, Marker::Disconnected));
    let pending = queue.take();
    drop(queue);
    if let Ok(dir) = DIR.try_lock() {
        drop(batch::write(&pending, &mut DayFiles(&dir)));
    }
}
