use std::{io, net::TcpStream, time::Duration};

use crate::{
    DiskSpaceEvent, DiskSpaceSample, MemoryEvent, ShutdownSignal, ShutdownSignals, StorageEvent,
    TcpEvent, TcpSample, TcpThresholds, WatcherConfig,
};

/// Identifies a probe whose sampling attempt failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchSource {
    Memory,
    Disk,
    Tcp,
}

/// A degradation, shutdown request, or unsuccessful sampling attempt.
#[derive(Debug)]
pub enum WatchEvent {
    Memory(MemoryEvent),
    Disk(DiskSpaceEvent),
    Tcp(TcpEvent),
    StorageSync(StorageEvent),
    Shutdown(ShutdownSignal),
    ProbeFailed {
        source: WatchSource,
        error: io::Error,
    },
}

#[derive(Debug)]
struct TcpWatch {
    stream: TcpStream,
    thresholds: TcpThresholds,
    previous: Option<TcpSample>,
}

/// A caller-driven watcher for runtime degradation and shutdown requests.
///
/// The caller chooses when and where to poll. Sampling runs on the calling
/// thread. Events reflect the current sample and can recur on later polls.
#[derive(Debug)]
pub struct Watcher {
    config: WatcherConfig,
    tcp: Option<TcpWatch>,
    shutdown: Option<ShutdownSignals>,
    shutdown_reported: bool,
}

impl Watcher {
    pub fn new(config: WatcherConfig) -> Self {
        Self {
            config,
            tcp: None,
            shutdown: None,
            shutdown_reported: false,
        }
    }

    /// Watches a clone of the supplied TCP stream. Replacing a stream resets
    /// its retransmission baseline. A failed clone leaves the prior watch active.
    pub fn watch_tcp(&mut self, stream: &TcpStream, thresholds: TcpThresholds) -> io::Result<()> {
        self.tcp = Some(TcpWatch {
            stream: stream.try_clone()?,
            thresholds,
            previous: None,
        });
        Ok(())
    }

    /// Drops the watcher's socket handle. Call when retiring a connection.
    pub fn clear_tcp(&mut self) {
        self.tcp = None;
    }

    /// Watches the process-wide shutdown latch.
    pub fn watch_shutdown(&mut self, signals: ShutdownSignals) {
        self.shutdown = Some(signals);
    }

    /// Samples configured sources. A sampling error is reported alongside
    /// events from the other sources. Once shutdown is requested, the first
    /// poll returns just the shutdown event and later polls return no events.
    pub fn poll(&mut self) -> Vec<WatchEvent> {
        if let Some(signal) = self.shutdown.and_then(|signals| signals.received()) {
            return if std::mem::replace(&mut self.shutdown_reported, true) {
                Vec::new()
            } else {
                vec![WatchEvent::Shutdown(signal)]
            };
        }

        let mut events = Vec::new();
        if let Some(probe) = self.config.memory {
            match probe.poll() {
                Ok(event) => events.extend(event.map(WatchEvent::Memory)),
                Err(error) => events.push(WatchEvent::ProbeFailed {
                    source: WatchSource::Memory,
                    error,
                }),
            }
        }
        if let Some(disk) = &self.config.disk {
            match DiskSpaceSample::read(&disk.directory) {
                Ok(sample) => events.extend(
                    sample
                        .low_space(disk.minimum_available_bytes)
                        .map(WatchEvent::Disk),
                ),
                Err(error) => events.push(WatchEvent::ProbeFailed {
                    source: WatchSource::Disk,
                    error,
                }),
            }
        }
        if let Some(tcp) = &mut self.tcp {
            match TcpSample::read(&tcp.stream) {
                Ok(current) => {
                    let previous = tcp.previous.replace(current);
                    events.extend(
                        tcp.thresholds
                            .events(previous, current)
                            .map(WatchEvent::Tcp),
                    );
                }
                Err(error) => {
                    tcp.previous = None;
                    events.push(WatchEvent::ProbeFailed {
                        source: WatchSource::Tcp,
                        error,
                    });
                }
            }
        }
        events
    }

    /// Evaluates an operation timed by the caller. The caller retains its I/O
    /// result and can continue to report a final sync during shutdown.
    pub fn observe_sync(&self, elapsed: Duration, result: &io::Result<()>) -> Option<WatchEvent> {
        self.config
            .storage_sync?
            .observe_sync(elapsed, result)
            .map(WatchEvent::StorageSync)
    }
}
