use std::{io, time::Duration};

use sentinel_io::{StorageEventKind, StorageProbe, WatchEvent, Watcher, WatcherConfig};

#[test]
fn default_watcher_has_no_probes() {
    let mut watcher = Watcher::new(WatcherConfig::default());
    assert!(watcher.poll().is_empty());
    assert!(watcher.observe_sync(Duration::ZERO, &Ok(())).is_none());
}

#[test]
fn watcher_preserves_the_sync_failure_for_its_caller() {
    let watcher = Watcher::new(WatcherConfig {
        storage_sync: Some(StorageProbe::new(Duration::from_millis(40))),
        ..WatcherConfig::default()
    });
    let result = Err(io::Error::from(io::ErrorKind::StorageFull));
    let event = watcher.observe_sync(Duration::from_millis(50), &result);

    assert!(matches!(event, Some(WatchEvent::StorageSync(event))
        if event.kind == StorageEventKind::SyncFailed { error_kind: io::ErrorKind::StorageFull }));
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::StorageFull);
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[test]
fn watcher_polls_disk_space_and_reports_probe_failures() -> io::Result<()> {
    use sentinel_io::{DiskWatch, WatchSource};
    use std::path::PathBuf;

    let mut watcher = Watcher::new(WatcherConfig {
        disk: Some(DiskWatch {
            directory: std::env::current_dir()?,
            minimum_available_bytes: u64::MAX,
        }),
        ..WatcherConfig::default()
    });
    assert!(matches!(watcher.poll().as_slice(), [WatchEvent::Disk(_)]));

    let mut watcher = Watcher::new(WatcherConfig {
        disk: Some(DiskWatch {
            directory: PathBuf::from("bad\0path"),
            minimum_available_bytes: u64::MAX,
        }),
        ..WatcherConfig::default()
    });
    assert!(
        matches!(watcher.poll().as_slice(), [WatchEvent::ProbeFailed { source: WatchSource::Disk, error }]
        if error.kind() == io::ErrorKind::InvalidInput)
    );
    Ok(())
}
