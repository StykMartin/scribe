//! `import_cert.exe <cert.der>`

use std::error::Error;
use std::{env, fs, io};

use scribe_tools::wide;
use windows_sys::Win32::Security::Cryptography::{
    CERT_STORE_ADD_REPLACE_EXISTING, CERT_STORE_PROV_SYSTEM_W, CERT_SYSTEM_STORE_CURRENT_USER,
    CertAddEncodedCertificateToStore, CertCloseStore, CertOpenStore, X509_ASN_ENCODING,
};

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args_os().nth(1).ok_or("usage: import_cert <cert.der>")?;
    let cert = fs::read(path)?;
    let root = wide("Root");
    // SAFETY: `root` is the store's NUL-terminated name.
    let store =
        unsafe { CertOpenStore(CERT_STORE_PROV_SYSTEM_W, 0, 0, CERT_SYSTEM_STORE_CURRENT_USER, root.as_ptr().cast()) };
    if store.is_null() {
        return Err(io::Error::last_os_error().into());
    }
    // SAFETY: `store` is open; `cert` is readable for the length passed.
    let added = unsafe {
        CertAddEncodedCertificateToStore(
            store,
            X509_ASN_ENCODING,
            cert.as_ptr(),
            u32::try_from(cert.len())?,
            CERT_STORE_ADD_REPLACE_EXISTING,
            std::ptr::null_mut(),
        )
    };
    let result = if added == 0 { Err(io::Error::last_os_error()) } else { Ok(()) };
    // SAFETY: `store` is open and closed once.
    unsafe { CertCloseStore(store, 0) };
    result?;
    println!("certificate trusted for this user");
    Ok(())
}
