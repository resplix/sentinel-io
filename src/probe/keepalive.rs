use std::{io, net::TcpStream, time::Duration};

/// TCP keepalive timing for an established connection.
///
/// Timing is expressed in positive whole seconds for consistent behavior
/// across Linux, macOS, and Windows. The OS controls the retry count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TcpKeepaliveConfig {
    idle: Duration,
    interval: Duration,
}

impl TcpKeepaliveConfig {
    /// Creates settings for the delay before the first probe and the interval
    /// between probes. Each value must be between 1 and 32,767 whole seconds.
    pub fn new(idle: Duration, interval: Duration) -> io::Result<Self> {
        for duration in [idle, interval] {
            if duration.subsec_nanos() != 0 || !(1..=32_767).contains(&duration.as_secs()) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "TCP keepalive timing must be between 1 and 32,767 whole seconds",
                ));
            }
        }

        Ok(Self { idle, interval })
    }

    /// Enables keepalive and applies the timing to this socket.
    ///
    /// The OS applies multiple socket options. If one fails, earlier options
    /// may already have changed. Configure the socket before sharing it.
    pub fn apply(&self, stream: &TcpStream) -> io::Result<()> {
        #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
        {
            let options = socket2::TcpKeepalive::new()
                .with_time(self.idle)
                .with_interval(self.interval);
            socket2::SockRef::from(stream).set_tcp_keepalive(&options)
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            let _ = stream;
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "TCP keepalive configuration requires Linux, macOS, or Windows",
            ))
        }
    }
}
