use std::path::PathBuf;

use crate::{MemoryProbe, StorageProbe};

/// Optional probes for a watcher. A default configuration has no probes.
#[derive(Debug, Default, Clone)]
pub struct WatcherConfig {
    pub memory: Option<MemoryProbe>,
    pub disk: Option<DiskWatch>,
    pub storage_sync: Option<StorageProbe>,
}

/// The directory and threshold for one filesystem space watch.
#[derive(Debug, Clone)]
pub struct DiskWatch {
    pub directory: PathBuf,
    pub minimum_available_bytes: u64,
}
