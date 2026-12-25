mod crossover;
mod install;
mod sign;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::{env, fs};

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

const TARGET: &str = if cfg!(windows) { "x86_64-pc-windows-msvc" } else { "x86_64-pc-windows-gnu" };

const USAGE: &str = "cargo xtask <command>

  check               rustfmt and clippy
  unit                unit tests
  integration         a fake game loads the built DLL (Windows, or macOS with CrossOver)
  test                all of the above
  install-test        install and uninstall with a fake game folder (Windows; the PC trusts one more certificate)
  build               build/saapi64.dll, signed except on Windows
  install             build, sign and copy the plugin into the game folder
  uninstall

The tests need cargo-nextest: https://nexte.st

SCRIBE_GAME: the game folder, if not the default one
SCRIBE_BOTTLE: the CrossOver bottle, if not \"Battle.net Desktop App\"";

fn main() -> ExitCode {
    let Err(e) = command() else { return ExitCode::SUCCESS };
    eprintln!("{e}");
    ExitCode::FAILURE
}

fn command() -> Result {
    let args: Vec<String> = env::args().skip(1).collect();
    env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))?;
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["check"] => check(),
        ["build"] => build().map(|dll| println!("{}", dll.display())),
        ["unit"] => unit(),
        ["integration"] => integration(),
        ["test"] => check().and_then(|()| unit()).and_then(|()| integration()),
        ["install-test"] => {
            nextest("install", &["-p", "integration", "--target", TARGET, "--run-ignored", "only"], None)
        }
        ["install"] => install::install(),
        ["uninstall"] => install::uninstall(),
        _ => Err(USAGE.into()),
    }
}

fn run(command: &mut Command) -> Result {
    let status = command.status().map_err(|e| format!("{}: {e}", command.get_program().display()))?;
    if status.success() { Ok(()) } else { Err(format!("{}: {status}", command.get_program().display()).into()) }
}

fn cargo(args: &[&str]) -> Command {
    let mut cargo = Command::new(env!("CARGO"));
    cargo.args(args);
    cargo
}

fn check() -> Result {
    run(&mut cargo(&["fmt", "--all", "--check"]))?;
    run(&mut cargo(&["clippy", "-p", "scribe-core", "-p", "xtask", "--all-targets", "--", "-D", "warnings"]))?;
    let windows =
        ["-p", "scribe-plugin", "-p", "integration", "-p", "scribe-tools", "--all-targets", "--target", TARGET];
    run(cargo(&["clippy", "--release"]).args(windows).args(["--", "-D", "warnings"]))
}

fn build() -> Result<PathBuf> {
    run(&mut cargo(&["build", "--release", "--locked", "-p", "scribe-plugin", "--target", TARGET]))?;
    let built = Path::new("target").join(TARGET).join("release").join("saapi64.dll");
    links_no_network(&built)?;
    let dll = env::current_dir()?.join("build").join("saapi64.dll");
    fs::create_dir_all("build")?;
    if cfg!(windows) {
        fs::copy(built, &dll)?;
    } else {
        sign::sign(&built, &dll)?;
    }
    Ok(dll)
}

fn links_no_network(dll: &Path) -> Result {
    let bytes = fs::read(dll)?.to_ascii_lowercase();
    for name in ["ws2_32.dll", "wsock32.dll", "winhttp.dll", "wininet.dll", "dnsapi.dll", "iphlpapi.dll"] {
        if bytes.windows(name.len()).any(|w| w == name.as_bytes()) {
            return Err(format!("the plugin links {name}").into());
        }
    }
    Ok(())
}

fn unit() -> Result {
    nextest("unit", &["-p", "scribe-core"], None)
}

fn integration() -> Result {
    if cfg!(target_os = "linux") {
        return Err("the integration tests need Windows, or macOS with CrossOver".into());
    }
    let dll = build()?;
    let mut args = vec!["-p", "integration", "--target", TARGET];
    let runner = crossover::cargo_runner();
    if cfg!(windows) {
        args.extend(["-E", "not test(signature_is_trusted)"]);
    } else {
        crossover::trust_certificate()?;
        args.extend(["--config", &runner]);
    }
    nextest("integration", &args, Some(&dll))
}

/// In CI the results are also kept in `target/reports/<suite>.xml`.
fn nextest(suite: &str, args: &[&str], dll: Option<&Path>) -> Result {
    let ci = env::var_os("CI").is_some();
    let mut nextest = cargo(&["nextest", "run", "--locked", "--profile", if ci { "ci" } else { "default" }]);
    nextest.args(args).envs(dll.map(|dll| ("SCRIBE_DLL", dll))).env("WINEDEBUG", "-all");
    let result = run(&mut nextest);
    let report = Path::new("target/nextest/ci/junit.xml");
    if ci && report.exists() {
        fs::create_dir_all("target/reports")?;
        fs::rename(report, format!("target/reports/{suite}.xml"))?;
    }
    result
}
