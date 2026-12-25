use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use crate::{Result, run};

pub fn key_dir() -> Result<PathBuf> {
    Ok(env::home_dir().ok_or("no home folder")?.join(".d4tts"))
}

pub fn sign(dll: &Path, signed: &Path) -> Result {
    let keys = key_dir()?;
    if !keys.join("key.pem").exists() {
        make_key(&keys)?;
    }
    if signed.exists() {
        fs::remove_file(signed)?;
    }
    let mut osslsigncode = Command::new("osslsigncode");
    osslsigncode.arg("sign").arg("-certs").arg(keys.join("cert.pem")).arg("-key").arg(keys.join("key.pem"));
    osslsigncode.args(["-h", "sha256", "-n", "scribe", "-in"]).arg(dll).arg("-out").arg(signed);
    run(&mut osslsigncode)
}

fn make_key(keys: &Path) -> Result {
    fs::create_dir_all(keys)?;
    let mut openssl = Command::new("openssl");
    openssl.args(["req", "-x509", "-newkey", "rsa:3072", "-nodes", "-days", "3650", "-subj", "/CN=scribe (local)"]);
    openssl.args(["-addext", "basicConstraints=critical,CA:FALSE"]);
    openssl.args(["-addext", "keyUsage=critical,digitalSignature", "-addext", "extendedKeyUsage=codeSigning"]);
    openssl.arg("-keyout").arg(keys.join("key.pem")).arg("-out").arg(keys.join("cert.pem"));
    run(Command::new("chmod").arg("700").arg(keys))?;
    run(&mut openssl)?;
    run(Command::new("chmod").arg("600").arg(keys.join("key.pem")))?;
    let mut der = Command::new("openssl");
    der.args(["x509", "-outform", "der", "-in"]).arg(keys.join("cert.pem")).arg("-out").arg(keys.join("cert.der"));
    run(&mut der)
}

/// The private key is deleted once the DLL is signed: whoever has it can sign programs this PC trusts.
pub fn sign_on_windows(dll: &Path) -> Result {
    let script = r#"
        $ErrorActionPreference = 'Stop'
        $cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject 'CN=scribe (local)' `
            -CertStoreLocation Cert:\CurrentUser\My -NotAfter (Get-Date).AddYears(10)
        $file = New-TemporaryFile
        try {
            Export-Certificate -Cert $cert -FilePath $file | Out-Null
            Import-Certificate -FilePath $file -CertStoreLocation "Cert:\$env:SCRIBE_CERT_STORE\Root" | Out-Null
            $signature = Set-AuthenticodeSignature $env:SCRIBE_DLL $cert -HashAlgorithm SHA256
            if ($signature.Status -ne 'Valid') { throw $signature.StatusMessage }
        } finally {
            Remove-Item $cert.PSPath -DeleteKey
            Remove-Item $file
        }
    "#;
    // Windows asks before it trusts a certificate for the user, which CI can't answer
    let store = env::var("SCRIBE_CERT_STORE").unwrap_or_else(|_| "CurrentUser".into());
    let mut powershell = Command::new("powershell");
    powershell.args(["-NoProfile", "-Command", script]).env("SCRIBE_DLL", dll).env("SCRIBE_CERT_STORE", store);
    // PowerShell 7's modules, inherited when started from it, break Windows PowerShell
    powershell.env_remove("PSModulePath");
    run(&mut powershell)
}
