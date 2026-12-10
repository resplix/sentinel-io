use std::{io, net::TcpStream, num::NonZeroU32, time::Duration};

/// TCP telemetry from a single connection at the time of sampling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TcpSample {
    /// Sent packets currently awaiting acknowledgment.
    pub unacked_packets: u32,
    /// Cumulative packet retransmissions on this connection.
    pub total_retransmissions: u32,
    /// Kernel-smoothed round-trip time, if the kernel reports an estimate.
    pub smoothed_rtt: Option<Duration>,
}

impl TcpSample {
    /// Reads telemetry for a connected stream using Linux `TCP_INFO`.
    ///
    /// Returns [`io::ErrorKind::Unsupported`] on other platforms or when the
    /// kernel omits a required field. Socket errors are returned to the caller.
    pub fn read(stream: &TcpStream) -> io::Result<Self> {
        #[cfg(target_os = "linux")]
        {
            crate::platform::linux::tcp_sample(stream)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = stream;
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "TCP_INFO sampling is available on Linux",
            ))
        }
    }
}

/// A TCP counter that reached its configured threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TcpEvent {
    UnackedPackets { count: u32, threshold: NonZeroU32 },
    Retransmissions { count: u32, threshold: NonZeroU32 },
}

/// Caller-selected TCP thresholds. An absent threshold disables its event.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TcpThresholds {
    pub unacked_packets: Option<NonZeroU32>,
    pub retransmissions_per_sample: Option<NonZeroU32>,
}

impl TcpThresholds {
    /// Evaluates a sample and yields up to one event per configured counter.
    ///
    /// Use consecutive samples from the same connection. Pass `None` for the
    /// first sample and after reconnecting. The retransmission threshold
    /// applies to the increase since the previous sample. A decreasing
    /// cumulative counter establishes a new baseline.
    pub fn events(
        &self,
        previous: Option<TcpSample>,
        current: TcpSample,
    ) -> impl Iterator<Item = TcpEvent> + use<> {
        let unacked = self
            .unacked_packets
            .filter(|threshold| current.unacked_packets >= threshold.get())
            .map(|threshold| TcpEvent::UnackedPackets {
                count: current.unacked_packets,
                threshold,
            });
        let retransmissions = previous
            .and_then(|sample| {
                current
                    .total_retransmissions
                    .checked_sub(sample.total_retransmissions)
            })
            .zip(self.retransmissions_per_sample)
            .filter(|(count, threshold)| *count >= threshold.get())
            .map(|(count, threshold)| TcpEvent::Retransmissions { count, threshold });

        [unacked, retransmissions].into_iter().flatten()
    }
}
