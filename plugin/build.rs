use winresource::{VersionInfo, WindowsResource};

const VFT_DLL: u64 = 2;

fn main() -> std::io::Result<()> {
    WindowsResource::new().set_language(0x409).set_version_info(VersionInfo::FILETYPE, VFT_DLL).compile()
}
