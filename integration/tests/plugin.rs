#![allow(clippy::unwrap_used, reason = "a failed step fails the test")]

mod harness;

use std::fs;

use harness::{Game, dll, folder, log, product_version, texts, trust_status, wait_until};

#[test]
fn logs_every_call_in_order() {
    let dir = folder("calls");
    let mut game = Game::start(&dir);
    game.say("first line\nsecond line");
    game.stop();
    game.braille("braille line");
    game.say("unicode: Berú ✦ Cathan’s");
    game.quit();
    assert_eq!(
        texts(&dir.join("scribe")),
        [
            "@@CONNECTED",
            "first line\x1fsecond line",
            "@@STOP",
            "@@BRL braille line",
            "unicode: Berú ✦ Cathan’s",
            "@@DISCONNECTED"
        ]
    );
}

#[test]
fn stamps_every_line_and_names_the_versions() {
    let dir = folder("stamps");
    let logs = dir.join("scribe");
    let game = Game::start(&dir);
    wait_until("the header is there", || log(&logs).iter().any(|l| l.text.starts_with("@@SCRIBE ")));
    game.quit();
    let lines = log(&logs);
    for line in &lines {
        let shape: String = line.stamp.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect();
        assert_eq!(shape, "0000-00-00 00:00:00.000");
    }
    let header = lines.iter().find(|l| l.text.starts_with("@@SCRIBE ")).unwrap();
    let versions = format!("@@SCRIBE format=1 plugin={} game=9.8.7.70000 pid=", env!("CARGO_PKG_VERSION"));
    assert!(header.text.starts_with(&versions), "{}", header.text);
}

#[test]
fn keeps_running_when_the_game_unloads_it() {
    let dir = folder("unload");
    let mut game = Game::start(&dir);
    game.say("before");
    game.unload();
    game.quit();
    assert_eq!(texts(&dir.join("scribe")), ["@@CONNECTED", "before", "@@DISCONNECTED"]);
}

#[test]
fn keeps_lines_until_the_folder_can_be_made() {
    let dir = folder("late");
    let logs = dir.join("scribe");
    fs::write(&logs, "a file in the way").unwrap();
    let mut game = Game::start(&dir);
    game.say("before");
    std::thread::sleep(std::time::Duration::from_millis(600));
    fs::remove_file(&logs).unwrap();
    wait_until("the folder is made", || logs.is_dir());
    game.say("after");
    game.quit();
    assert_eq!(texts(&logs), ["@@CONNECTED", "before", "after", "@@DISCONNECTED"]);
}

#[test]
fn says_why_in_error_txt_until_writing_works() {
    let dir = folder("error");
    let error = dir.join("scribe").join("error.txt");
    let mut game = Game::start(&dir);
    wait_until("the log is there", || fs::read_dir(dir.join("scribe")).unwrap().next().is_some());
    let day = fs::read_dir(dir.join("scribe")).unwrap().next().unwrap().unwrap().path();
    fs::remove_file(&day).unwrap();
    fs::create_dir(&day).unwrap();
    game.say("while it fails");
    wait_until("error.txt is there", || fs::read_to_string(&error).is_ok_and(|e| e.contains("can't write its logs")));
    fs::remove_dir(&day).unwrap();
    wait_until("error.txt is gone", || !error.exists());
    game.quit();
    assert!(texts(&dir.join("scribe")).contains(&"while it fails".into()));
}

#[test]
fn loses_and_reorders_nothing_from_four_threads() {
    let dir = folder("threads");
    let mut game = Game::start(&dir);
    game.say_from_threads();
    game.quit();
    let lines = texts(&dir.join("scribe"));
    for t in 0..4 {
        let prefix = format!("thread {t} line ");
        let seen: Vec<usize> = lines.iter().filter_map(|l| l.strip_prefix(&prefix)?.parse().ok()).collect();
        assert!(seen.iter().copied().eq(0..5000), "thread {t}: {} lines", seen.len());
    }
}

#[test]
fn has_its_version_in_the_file_properties() {
    assert_eq!(product_version(&dll()), env!("CARGO_PKG_VERSION"));
}

#[test]
fn signature_is_trusted() {
    assert_eq!(trust_status(&dll()), 0);
}
