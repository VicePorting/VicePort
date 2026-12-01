#[cfg(windows)]
pub fn windows_build() -> Option<u32> {
    #[repr(C)]
    struct OsVersionInfo {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform: u32,
        csd: [u16; 128],
        sp_major: u16,
        sp_minor: u16,
        suite_mask: u16,
        product_type: u8,
        reserved: u8,
    }

    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlGetVersion(info: *mut OsVersionInfo) -> i32;
    }

    let mut v = OsVersionInfo {
        size: std::mem::size_of::<OsVersionInfo>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform: 0,
        csd: [0; 128],
        sp_major: 0,
        sp_minor: 0,
        suite_mask: 0,
        product_type: 0,
        reserved: 0,
    };

    // SAFETY: valid buffer with size set per Windows SDK.
    let s = unsafe { RtlGetVersion(&mut v) };

    if s == 0 {
        Some(v.build)
    } else {
        None
    }
}