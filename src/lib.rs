#![deny(unsafe_code)]
#![doc = include_str!("../README.md")]

#[cfg(target_os = "linux")]
mod platform;
mod probe;

pub use probe::network::{TcpEvent, TcpSample, TcpThresholds};
pub use probe::storage::{StorageEvent, StorageEventKind, StorageProbe, SyncObservation};
