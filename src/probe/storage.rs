use std::{
    fs::File,
    io,
    time::{Duration, Instant},
};

/// Classifies the result of one caller-owned storage sync.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageEventKind {
    /// A successful sync reached the configured latency threshold.
    SlowSync { threshold: Duration },
    /// The sync returned an I/O error.
    SyncFailed { error_kind: io::ErrorKind },
}

/// A storage degradation detected during a single sync.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageEvent {
    pub kind: StorageEventKind,
    pub elapsed: Duration,
}

/// The original sync result and any degradation detected alongside it.
#[derive(Debug)]
#[must_use = "the sync result and degradation event should be handled"]
pub struct SyncObservation {
    pub result: io::Result<()>,
    pub event: Option<StorageEvent>,
}

/// Observes storage syncs against an explicit latency threshold.
///
/// Each operation is evaluated independently. The caller owns event delivery
/// and decides how to respond.
#[derive(Debug, Clone, Copy)]
pub struct StorageProbe {
    slow_sync_threshold: Duration,
}

impl StorageProbe {
    /// Successful syncs at or above the threshold emit an event.
    /// A zero threshold emits an event for every successful sync.
    pub const fn new(slow_sync_threshold: Duration) -> Self {
        Self {
            slow_sync_threshold,
        }
    }

    /// Measures one call to [`File::sync_data`].
    pub fn sync_data(&self, file: &File) -> SyncObservation {
        self.measure_sync(|| file.sync_data())
    }

    /// Runs a synchronous storage operation once and measures its elapsed time.
    pub fn measure_sync(&self, sync: impl FnOnce() -> io::Result<()>) -> SyncObservation {
        let start = Instant::now();
        let result = sync();
        let event = self.observe_sync(start.elapsed(), &result);
        SyncObservation { result, event }
    }

    /// Evaluates a storage operation timed by the caller.
    ///
    /// Failed syncs emit a single failure event even if they exceed the latency
    /// threshold. The event still includes the elapsed time.
    pub fn observe_sync(
        &self,
        elapsed: Duration,
        result: &io::Result<()>,
    ) -> Option<StorageEvent> {
        let kind = match result {
            Err(error) => StorageEventKind::SyncFailed {
                error_kind: error.kind(),
            },
            Ok(()) if elapsed >= self.slow_sync_threshold => StorageEventKind::SlowSync {
                threshold: self.slow_sync_threshold,
            },
            Ok(()) => return None,
        };
        Some(StorageEvent { kind, elapsed })
    }
}
