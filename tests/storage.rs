use std::{cell::Cell, io, time::Duration};

use sentinel_io::{StorageEvent, StorageEventKind, StorageProbe};

#[test]
fn successful_syncs_emit_at_and_above_the_threshold() {
    let threshold = Duration::from_millis(20);
    let probe = StorageProbe::new(threshold);

    assert_eq!(
        probe.observe_sync(threshold - Duration::from_nanos(1), &Ok(())),
        None
    );

    for elapsed in [threshold, threshold + Duration::from_nanos(1)] {
        assert_eq!(
            probe.observe_sync(elapsed, &Ok(())),
            Some(StorageEvent {
                kind: StorageEventKind::SlowSync { threshold },
                elapsed,
            })
        );
    }
}

#[test]
fn zero_threshold_emits_for_every_successful_sync() {
    let probe = StorageProbe::new(Duration::ZERO);

    assert_eq!(
        probe.observe_sync(Duration::ZERO, &Ok(())),
        Some(StorageEvent {
            kind: StorageEventKind::SlowSync {
                threshold: Duration::ZERO,
            },
            elapsed: Duration::ZERO,
        })
    );
}

#[test]
fn failed_syncs_emit_a_failure_event_regardless_of_latency() {
    let threshold = Duration::from_millis(20);
    let probe = StorageProbe::new(threshold);
    let error_kind = io::ErrorKind::PermissionDenied;
    let result = Err(io::Error::from(error_kind));

    for elapsed in [Duration::ZERO, threshold * 2] {
        assert_eq!(
            probe.observe_sync(elapsed, &result),
            Some(StorageEvent {
                kind: StorageEventKind::SyncFailed { error_kind },
                elapsed,
            })
        );
    }
}

#[test]
fn measured_sync_runs_once_and_preserves_the_original_error() {
    let probe = StorageProbe::new(Duration::from_millis(20));
    let calls = Cell::new(0);
    let observation = probe.measure_sync(|| {
        calls.set(calls.get() + 1);
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "sync failed on test device",
        ))
    });

    assert_eq!(calls.get(), 1);
    assert_eq!(
        observation.event.unwrap().kind,
        StorageEventKind::SyncFailed {
            error_kind: io::ErrorKind::PermissionDenied,
        }
    );
    let error = observation.result.unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(error.to_string(), "sync failed on test device");
}
