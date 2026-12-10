#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
mod linux;
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
mod macos;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod windows;

#[cfg(target_os = "linux")]
pub(crate) use linux::tcp_sample;
#[cfg(target_os = "macos")]
pub(crate) use macos::tcp_sample;
#[cfg(target_os = "windows")]
pub(crate) use windows::tcp_sample;

#[cfg(target_os = "linux")]
mod linux_memory;
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[allow(unsafe_code)]
mod unix_disk;

#[cfg(target_os = "linux")]
pub(crate) use linux_memory::{cgroup_memory_sample, memory_sample};
#[cfg(target_os = "macos")]
pub(crate) use macos::memory_sample;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) use unix_disk::disk_space_sample;
#[cfg(target_os = "windows")]
pub(crate) use windows::{disk_space_sample, memory_sample};

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[allow(unsafe_code)]
mod unix_signal;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) use unix_signal::install_shutdown_handlers;
#[cfg(target_os = "windows")]
pub(crate) use windows::install_shutdown_handlers;
