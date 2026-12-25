#![cfg(target_env = "msvc")]
#![allow(clippy::unwrap_used, reason = "a failed step fails the test")]

mod harness;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use harness::{folder, trust_status};

fn xtask(command: &str, game: &Path) {
    let status = Command::new("cargo")
        .args(["xtask", command])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .env("SCRIBE_GAME", game)
        // Windows asks before it trusts a certificate for the user only
        .env("SCRIBE_CERT_STORE", "LocalMachine")
        .status()
        .unwrap();
    assert!(status.success(), "cargo xtask {command}");
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let paths = entries.map(|e| e.unwrap().path());
    paths.flat_map(|p| if p.is_dir() { files(&p) } else { vec![p] }).collect()
}

fn private_keys() -> Vec<PathBuf> {
    files(&Path::new(&env::var_os("APPDATA").unwrap()).join("Microsoft").join("Crypto"))
}

#[test]
#[ignore = "makes this PC trust a certificate: for CI, cargo xtask install-test"]
fn installs_a_trusted_plugin_leaves_no_key_and_uninstalls() {
    let game = folder("Diablo IV");
    fs::write(game.join("Diablo IV.exe"), "").unwrap();
    let plugin = game.join("saapi64.dll");
    let keys = private_keys();

    xtask("install", &game);
    assert_eq!(trust_status(&plugin), 0);
    assert_eq!(private_keys(), keys);

    xtask("uninstall", &game);
    assert!(!plugin.exists());
}
