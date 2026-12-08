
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

## Planned capabilities

### Network monitoring
- TCP keepalive configuration.
- Linux TCP_INFO telemetry.
- Retransmission and unacknowledged packet monitoring.
- Connection degradation detection.
- Platform-specific network telemetry adapters.

### Storage monitoring
- `sync_data()` latency observation.
- Storage synchronization delay detection.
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

Early development. Platform coverage, detection accuracy, and runtime overhead require validation.

## License

Apache-2.0 OR MIT
