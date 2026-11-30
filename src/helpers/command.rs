#[cfg(not(windows))]
pub fn silent_cmd(name: &str) -> std::process::Command {
    std::process::Command::new(name)
}

pub fn vice_version(vice_exe: &str) -> String {
    static R: std::sync::OnceLock<String> = std::sync::OnceLock::new();

    R.get_or_init(|| {
        if vice_exe.is_empty() {
            return String::new();
        }

        silent_cmd(vice_exe)
            .arg("--version")
            .output()
            .ok()
            .and_then(|o| if o.status.success() { Some(o) } else { None })
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    })
    .clone()
}