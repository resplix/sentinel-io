
# sentinel-io

**A runtime fault-detection and health-monitoring library for systems infrastructure.**

`sentinel-io` provides a composable detection boundary for Rust infrastructure applications. It monitors network telemetry, storage behavior, memory pressure, and process signals, exposing structured degradation events through a lightweight library API.

The goal is to help storage engines, replication workers, WAL implementations, and distributed infrastructure react to deteriorating operating conditions before they become unrecoverable failures.

## Motivation

Infrastructure systems operate under imperfect conditions:

- TCP connections can become stalled or degraded.
- Network retransmissions can increase latency.
- Storage synchronization can experience unpredictable delays.
- Memory pressure can threaten bounded resource consumption.
- Processes can receive termination signals during active writes.

Rather than implementing independent health-monitoring mechanisms in every infrastructure project, `sentinel-io` aims to provide a reusable detection boundary.

## Observe a storage sync

`StorageProbe` emits a structured event for a sync failure or for a successful
sync that reaches the configured latency threshold. The caller gets the original
I/O result and can forward the event to its own logs or metrics.

```rust
use std::{fs::File, io, time::Duration};

use sentinel_io::StorageProbe;

fn sync_segment(segment: &File, probe: &StorageProbe) -> io::Result<()> {
    let observation = probe.sync_data(segment);
    if let Some(event) = observation.event {
        eprintln!("segment sync: {event:?}");
    }
    observation.result
}

let probe = StorageProbe::new(Duration::from_millis(50));
# let _ = (probe, sync_segment);
```

Use `measure_sync` to wrap an existing synchronous storage operation or
`observe_sync` to classify a duration and result measured by the caller.

## Planned capabilities

### Network monitoring
- TCP keepalive configuration.
- Linux TCP_INFO telemetry.
- Retransmission and unacknowledged packet monitoring.
- Connection degradation detection.
- Platform-specific network telemetry adapters.

### Additional storage monitoring
- Available disk-space monitoring.
- Storage pressure events.

### Memory monitoring
- Linux Pressure Stall Information (PSI).
- cgroups v2 memory pressure.
- Platform-specific memory notifications.
- Configurable memory thresholds.

### Process monitoring
- SIGINT and SIGTERM handling.
- Graceful shutdown notifications.
- Structured degradation events.

## Architecture

```text
Application / Infrastructure Worker
              |
              v
          sentinel-io
              |
      +-------+-------+
      |       |       |
    Network Storage Memory
      |       |       |
      +-------+-------+
              |
              v
      Degradation Signals
              |
              v
       Application Policy
```

The library reports conditions. The consuming application decides whether to flush a WAL, throttle ingestion, reconnect, or shut down.

## Design principles

- Composable library API.
- Explicit detection thresholds.
- Minimal overhead.
- Platform-specific implementations behind stable interfaces.
- No application-specific recovery policy.
- Observable and testable behavior.

## Intended consumers

- WAL implementations.
- CDC and replication engines.
- Storage engines.
- Distributed workers.
- Network infrastructure.
- Crash-tolerant applications.

## Development status

Early development. Storage sync observation is implemented. Network, memory, process, and disk-space probes are planned.

## License

Apache-2.0 OR MIT
