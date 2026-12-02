#[cfg(not(windows))]
pub fn silent_cmd(name: &str) -> std::process::Command {
    std::process::Command::new(name)
}

#[cfg(windows)]
fn silent_cmd(name: &str) -> std::process::Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new(name);
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    cmd
}


#[cfg(windows)]
pub fn nvidia_driver_version() -> Option<(u32, u32)> {
    static R: std::sync::OnceLock<Option<(u32, u32)>> = std::sync::OnceLock::new();
    *R.get_or_init(|| {
        // nvidia-smi ships with every NVIDIA driver install and parses cleanly.
        let out = silent_cmd("nvidia-smi")
            .args(["--query-gpu=driver_version", "--format=csv,noheader"])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let mut parts = text.split('.');
        let major = parts.next()?.parse::<u32>().ok()?;
        let minor = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
        Some((major, minor))
    })
}