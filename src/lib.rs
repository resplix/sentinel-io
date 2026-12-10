#![deny(unsafe_code)]
#![doc = include_str!("../README.md")]

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
mod platform;
mod probe;

pub use probe::network::{TcpEvent, TcpMetric, TcpSample, TcpThresholds};
pub use probe::storage::{StorageEvent, StorageEventKind, StorageProbe, SyncObservation};
