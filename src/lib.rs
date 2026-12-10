#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

mod probe;

pub use probe::storage::{StorageEvent, StorageEventKind, StorageProbe, SyncObservation};
