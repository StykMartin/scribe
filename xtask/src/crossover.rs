use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{Result, TARGET, cargo, run, sign};

const WINE: &str = "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine";

fn bottle() -> String {
    env::var("SCRIBE_BOTTLE").unwrap_or_else(|_| "Battle.net Desktop App".into())
}

fn drive_c() -> Result<PathBuf> {
    let bottles = env::home_dir().ok_or("no home folder")?.join("Library/Application Support/CrossOver/Bottles");
    Ok(bottles.join(bottle()).join("drive_c"))
}

pub fn game() -> Result<PathBuf> {
    Ok(drive_c()?.join("Program Files (x86)/Diablo IV"))
}

pub fn local_app_data() -> Result<PathBuf> {
    Ok(drive_c()?.join("users/crossover/AppData/Local"))
}

/// Runs the Windows test program in the bottle.
pub fn cargo_runner() -> String {
    format!("target.{TARGET}.runner = [{WINE:?}, \"--bottle\", {:?}]", bottle())
}

fn windows_path(path: &Path) -> String {
    format!("Z:{}", path.display()).replace('/', "\\")
}

fn wine(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut wine = Command::new(WINE);
    wine.arg("--bottle").arg(bottle()).arg(program).env("WINEDEBUG", "-all");
    wine
}

pub fn trust_certificate() -> Result {
    run(&mut cargo(&["build", "--release", "--locked", "-p", "scribe-tools", "--target", TARGET]))?;
    let import = env::current_dir()?.join("target").join(TARGET).join("release").join("import_cert.exe");
    run(wine(windows_path(&import)).arg(windows_path(&sign::key_dir()?.join("cert.der"))))
}

/// The game only turns its screen reader on when a voice for its language exists.
pub fn give_the_voice_a_language() -> Result {
    let reg = env::current_dir()?.join("xtask").join("voice.reg");
    run(wine("regedit").arg("/S").arg(windows_path(&reg)))
}
