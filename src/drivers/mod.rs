#[cfg(windows)]
pub mod nvidiaversion;

#[cfg(windows)]
pub use nvidiaversion::nvidia_driver_version;