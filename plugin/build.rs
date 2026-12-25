use std::path::Path;
use std::{env, fs};

fn main() {
    let version = env!("CARGO_PKG_VERSION");
    let numbers = version.split('-').next().unwrap_or(version).replace('.', ",");
    let rc = format!(
        r#"1 VERSIONINFO
FILEVERSION {numbers},0
PRODUCTVERSION {numbers},0
FILETYPE 2
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "ProductName", "scribe"
      VALUE "FileDescription", "scribe, a screen reader plugin for Diablo IV"
      VALUE "OriginalFilename", "saapi64.dll"
      VALUE "FileVersion", "{version}"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    );
    let file = Path::new(&env::var_os("OUT_DIR").expect("Cargo sets it")).join("version.rc");
    fs::write(&file, rc).expect("OUT_DIR is writable");
    embed_resource::compile_for_cdylib(&file, embed_resource::NONE).manifest_required().expect("version.rc compiles");
}
