#[cfg(windows)]
pub fn ram_gb() -> u64 {
    static R: std::sync::OnceLock<u64> = std::sync::OnceLock::new();

    *R.get_or_init(|| {
        extern "system" {
            fn GetPhysicallyInstalledSystemMemory(total_kb: *mut u64) -> i32;
        }

        let mut kb: u64 = 0;

        unsafe {
            if GetPhysicallyInstalledSystemMemory(&mut kb) != 0 {
                return kb / (1024 * 1024);
            }
        }

        0
    })
}