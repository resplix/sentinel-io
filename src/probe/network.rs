use std::{io, net::TcpStream, num::NonZeroU64, time::Duration};

/// TCP telemetry from one connection. An absent counter is unavailable.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TcpSample {
    /// Sent packets currently awaiting acknowledgment.
    pub unacked_packets: Option<u64>,
    /// Sent bytes currently awaiting acknowledgment.
    pub unacked_bytes: Option<u64>,
    /// Cumulative packet retransmissions on this connection.
    pub retransmitted_packets: Option<u64>,
    /// Cumulative byte retransmissions on this connection.
    pub retransmitted_bytes: Option<u64>,
    /// Kernel round-trip-time estimate, when available.
    pub smoothed_rtt: Option<Duration>,
}

impl TcpSample {
    /// Reads telemetry for a connected stream on Linux, macOS, or Windows.
    ///
    /// Returns [`io::ErrorKind::Unsupported`] on other platforms. Socket errors
    /// are returned to the caller.
    pub fn read(stream: &TcpStream) -> io::Result<Self> {
        #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
        {
            crate::platform::tcp_sample(stream)
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            let _ = stream;
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "TCP sampling requires Linux, macOS, or Windows",
            ))
        }
    }
}

/// The unit and meaning of a TCP counter event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TcpMetric {
    UnackedPackets,
    UnackedBytes,
    RetransmittedPackets,
    RetransmittedBytes,
}

/// A TCP counter that met or exceeded its configured threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TcpEvent {
    pub metric: TcpMetric,
    pub count: u64,
    pub threshold: NonZeroU64,
}

/// Caller-selected TCP thresholds. An absent threshold disables its event.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TcpThresholds {
    pub unacked_packets: Option<NonZeroU64>,
    pub unacked_bytes: Option<NonZeroU64>,
    pub retransmitted_packets_per_sample: Option<NonZeroU64>,
    pub retransmitted_bytes_per_sample: Option<NonZeroU64>,
}

impl TcpThresholds {
    /// Yields up to one event per configured and available counter.
    ///
    /// Use consecutive samples from the same connection. Pass `None` for the
    /// first sample and after reconnecting. Retransmission thresholds apply to
    /// the increase since the previous sample. A decreasing cumulative
    /// counter establishes a new baseline.
    pub fn events(
        &self,
        previous: Option<TcpSample>,
        current: TcpSample,
    ) -> impl Iterator<Item = TcpEvent> + use<> {
        let previous = previous.unwrap_or_default();
        [
            (
                TcpMetric::UnackedPackets,
                current.unacked_packets,
                self.unacked_packets,
            ),
            (
                TcpMetric::UnackedBytes,
                current.unacked_bytes,
                self.unacked_bytes,
            ),
            (
                TcpMetric::RetransmittedPackets,
                counter_increase(
                    previous.retransmitted_packets,
                    current.retransmitted_packets,
                ),
                self.retransmitted_packets_per_sample,
            ),
            (
                TcpMetric::RetransmittedBytes,
                counter_increase(previous.retransmitted_bytes, current.retransmitted_bytes),
                self.retransmitted_bytes_per_sample,
            ),
        ]
        .into_iter()
        .filter_map(|(metric, count, threshold)| {
            let (count, threshold) = count.zip(threshold)?;
            (count >= threshold.get()).then_some(TcpEvent {
                metric,
                count,
                threshold,
            })
        })
    }
}

fn counter_increase(previous: Option<u64>, current: Option<u64>) -> Option<u64> {
    current?.checked_sub(previous?)
}
