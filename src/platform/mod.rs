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
