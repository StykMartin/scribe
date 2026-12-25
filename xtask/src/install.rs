use std::path::PathBuf;
use std::process::Command;
use std::{env, fs};

use crate::{Result, build, crossover, sign};

pub fn install() -> Result {
    let game = closed_game()?;
    let dll = build()?;
    if cfg!(windows) {
        sign::sign_on_windows(&dll)?;
    } else {
        crossover::trust_certificate()?;
        crossover::give_the_voice_a_language()?;
    }
    fs::copy(&dll, game.join("saapi64.dll")).map_err(|e| format!("{}: {e}", game.display()))?;
    println!("Installed in {}", game.display());
    println!("Logs: {}", logs()?.display());
    println!("In the game's accessibility options, turn on Screen Reader and 3rd Party Screen Reader.");
    Ok(())
}

pub fn uninstall() -> Result {
    let game = closed_game()?;
    let dll = game.join("saapi64.dll");
    if dll.exists() {
        fs::remove_file(dll)?;
    }
    println!("Removed from {}. The logs and the \"scribe (local)\" certificate are still there.", game.display());
    Ok(())
}

fn logs() -> Result<PathBuf> {
    let local = if cfg!(windows) {
        env::var_os("LOCALAPPDATA").ok_or("no LOCALAPPDATA")?.into()
    } else {
        crossover::local_app_data()?
    };
    Ok(local.join("scribe"))
}

fn closed_game() -> Result<PathBuf> {
    if cfg!(target_os = "linux") {
        return Err("install works on Windows, and on macOS with CrossOver".into());
    }
    let game = match env::var_os("SCRIBE_GAME") {
        Some(dir) => dir.into(),
        None if cfg!(windows) => r"C:\Program Files (x86)\Diablo IV".into(),
        None => crossover::game()?,
    };
    if !game.join("Diablo IV.exe").exists() {
        return Err(format!("no Diablo IV in {}: set SCRIBE_GAME to its folder", game.display()).into());
    }
    if running()? {
        return Err("close Diablo IV first".into());
    }
    Ok(game)
}

fn running() -> Result<bool> {
    if cfg!(windows) {
        let list = Command::new("tasklist").args(["/FI", "IMAGENAME eq Diablo IV.exe"]).output()?;
        return Ok(String::from_utf8_lossy(&list.stdout).contains("Diablo IV.exe"));
    }
    Ok(Command::new("pgrep").args(["-f", r"Diablo IV[\/]Diablo IV\.exe"]).output()?.status.success())
}
