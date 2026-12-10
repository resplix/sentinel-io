# Operating Sentinel

Sentinel uses caller-driven probes. A worker or coordinator chooses when to
sample, where to log events, and how to respond. In an async application, run
sampling that may block on a dedicated thread or blocking executor. A slow
filesystem can delay a polling call. The shutdown latch can be read
independently from the polling thread.

## TCP telemetry and keepalive

Apply [keepalive settings](../README.md#observe-a-tcp-connection) to each new
connection. Idle time controls when the kernel sends its first probe, and
interval controls the time between probes. OS policy controls the number of
attempts. When a connection fails, the application observes the error in its
normal I/O path. Use protocol deadlines for application progress and use
TCP counters for transport degradation.

The Linux backend uses packet counts. The macOS backend reads cumulative
retransmitted bytes. Windows reads unacknowledged and retransmitted bytes.
An absent counter has no threshold event. Zero is a valid reading. Sample
retransmissions at a consistent cadence and reset the baseline on reconnect.
A failed sample or a decreasing counter also resets the effective baseline.
If a stream is retired, clear its watcher so the watcher's cloned handle can
close. Threshold events can recur at every poll, so rate-limit alert delivery
if required by your application's policy.

## Memory pressure

On Linux, PSI `some` measures time during which at least one task is stalled
and `full` measures time during which all non-idle tasks are stalled. Use
`MemoryProbe::new` with percentages for the two 10-second averages. A default
probe applies the native Windows and macOS pressure conditions. To monitor a
container or workload's cgroup rather than the whole host, pass the cgroup v2
directory to `MemorySample::read_cgroup` and evaluate it with
`MemoryProbe::observe`. Log a sampling failure for kernels or environments
that don't expose PSI, so lack of telemetry is visible.

## Disk space and durability

Sample the directory where your worker actually writes durable state. A
space reading can change before a write, so handle failed writes and syncs
through their I/O results. Set the free-space threshold to cover expected
growth and temporary work during your application's response period.

Use `StorageProbe` around the actual sync, or pass a duration and I/O result
to the watcher. A slow successful sync and a failed sync generate different
events. The I/O result remains the basis for the caller's durability
decision. Use the storage engine's own write, sync, and acknowledgement
protocol to decide when recovery can trust a checkpoint.

## Shutdown lifecycle

The CLI may opt in to process-wide handling of SIGINT and SIGTERM on Linux
and macOS, or Ctrl+C and Ctrl+Break on Windows. Install before workers start
and before another signal handler takes ownership. Applications with their
own shutdown integration can use the probes and watcher independently.
A registered watcher stops sampling on the first observed request and
returns one shutdown event. Workers can inspect the same latch between
batches and report storage observations during their final flush.

Windows console close, service stop, and logoff require the application's
own lifecycle integration. A forced process kill is recovered by the
application's durability and replay protocol.

## Example

Run the TCP monitor against an endpoint you control.

```sh
cargo run --example tcp_monitor -- 127.0.0.1:9000
```
