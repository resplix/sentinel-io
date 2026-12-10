
# sentinel-io

**A runtime fault-detection and health-monitoring library for systems infrastructure.**

`sentinel-io` provides a composable detection boundary for Rust infrastructure applications. It monitors network telemetry, storage behavior, memory pressure, and process signals, exposing structured degradation events through a lightweight library API.

The goal is to help storage engines, replication workers, WAL implementations, and distributed infrastructure react to deteriorating operating conditions before they become unrecoverable failures.

## Installation

The crates.io package is named `resplix-sentinel-io`. The Rust library
is named `sentinel_io`. Once v1 is published, add this dependency.

```toml
[dependencies]
sentinel_io = { package = "resplix-sentinel-io", version = "1" }
```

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

## Observe a TCP connection

`TcpSample::read` reads TCP telemetry from a connected `TcpStream`. Available
counters depend on the platform and are represented as `Some(count)` even
when the count is zero.

| Platform | Native interface | Counters available |
| --- | --- | --- |
| Linux | `TCP_INFO` | Unacknowledged packets and retransmitted packets |
| macOS | `TCP_CONNECTION_INFO` | Retransmitted bytes |
| Windows 10 1703 or later | WinSock `SIO_TCP_INFO` | Unacknowledged bytes and retransmitted bytes |

All three backends expose the kernel's RTT estimate when available.
`TcpThresholds::events` reports when a configured counter reaches its
threshold. Configure packet and byte thresholds in their own units. Evaluate
retransmissions over consecutive samples on the same connection, and reset
the baseline on reconnect. The caller chooses the sampling interval and
handles socket I/O errors and timeouts. Passive TCP metrics depend on traffic
and can stay unchanged during an idle disconnect.

Use `TcpKeepaliveConfig` to enable kernel keepalive and set the idle and
probe interval on each new socket. Both values are positive whole seconds.
The OS controls the retry count and surfaces a dead connection through
normal socket I/O.

```rust,no_run
use std::{net::TcpStream, time::Duration};

use sentinel_io::TcpKeepaliveConfig;

# fn main() -> std::io::Result<()> {
let stream = TcpStream::connect("127.0.0.1:9000")?;
TcpKeepaliveConfig::new(Duration::from_secs(30), Duration::from_secs(5))?
    .apply(&stream)?;
# Ok(())
# }
```

## Observe memory and disk pressure

| Platform | System memory pressure | Available filesystem space |
| --- | --- | --- |
| Linux | PSI `some` and `full` 10-second averages | `statvfs` |
| macOS | Kernel normal, warning, and critical pressure levels | `statvfs` |
| Windows | System low-memory condition | `GetDiskFreeSpaceExW` |

`MemoryProbe` uses the OS pressure condition on macOS and Windows. Enable Linux
events by choosing PSI thresholds in percent. Linux also supports sampling an
explicit cgroup v2 directory with `MemorySample::read_cgroup`.

`DiskSpaceSample::read` samples the filesystem containing an existing
directory. Pass the directory that holds your WAL or output files, since
mounts can have different free space. Compare the available bytes with your
minimum using `low_space`. Use `StorageProbe` for errors and latency on actual
sync operations.

```no_run
use sentinel_io::{DiskSpaceSample, MemoryProbe};

# fn main() -> std::io::Result<()> {
let available = DiskSpaceSample::read("./data")?;
if let Some(event) = available.low_space(512 * 1024 * 1024) {
    eprintln!("low disk space: {event:?}");
}

let memory = MemoryProbe::new(Some(10.0), Some(5.0))?;
if let Some(event) = memory.poll()? {
    eprintln!("memory pressure: {event:?}");
}
# Ok(())
# }
```

## Watch for degradation and shutdown

`Watcher` polls configured memory, disk, and TCP probes on the caller's
schedule. Each poll returns structured events and sampling failures. A
failed probe leaves the other probes available. For storage sync events,
pass the measured duration and I/O result to `Watcher::observe_sync`.

Call `ShutdownSignals::install` once during CLI startup to take ownership of
SIGINT and SIGTERM on Linux/macOS or Ctrl+C and Ctrl+Break on Windows. The
first request is latched for the process lifetime. A watcher reports it once
and stops polling. Install before starting worker threads or registering
other handlers. Windows console close, logoff, and service stop use different
lifecycle mechanisms.

```no_run
use sentinel_io::{DiskWatch, ShutdownSignals, WatchEvent, Watcher, WatcherConfig};

# fn main() -> std::io::Result<()> {
let mut watcher = Watcher::new(WatcherConfig {
    disk: Some(DiskWatch {
        directory: "./data".into(),
        minimum_available_bytes: 512 * 1024 * 1024,
    }),
    ..WatcherConfig::default()
});
watcher.watch_shutdown(ShutdownSignals::install()?);

for event in watcher.poll() {
    match event {
        WatchEvent::Shutdown(signal) => {
            eprintln!("shutdown requested: {signal:?}");
            // Stop accepting work, flush checkpoints, and exit.
        }
        event => eprintln!("{event:?}"),
    }
}
# Ok(())
# }
```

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

The first stable release is in validation. See the [operating guide](docs/operations.md) for integration details and the [release guide](docs/releasing.md) for verification steps. The project uses current stable Rust for its platform checks.

## License

Apache-2.0 OR MIT
