#![deny(unsafe_code)]
#![doc = include_str!("../README.md")]

mod config;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
mod platform;
mod probe;
mod signal;
mod watcher;

pub use config::{DiskWatch, WatcherConfig};
pub use probe::disk::{DiskSpaceEvent, DiskSpaceSample};
pub use probe::keepalive::TcpKeepaliveConfig;
pub use probe::memory::{
    MacosMemoryPressure, MemoryEvent, MemoryProbe, MemorySample, MemoryTrigger,
};
pub use probe::network::{TcpEvent, TcpMetric, TcpSample, TcpThresholds};
pub use probe::storage::{StorageEvent, StorageEventKind, StorageProbe, SyncObservation};
pub use signal::{ShutdownSignal, ShutdownSignals};
pub use watcher::{WatchEvent, WatchSource, Watcher};
