use std::{io, time::Duration};

use sentinel_io::TcpKeepaliveConfig;

#[test]
fn keepalive_rejects_values_that_cannot_be_applied_portably() {
    let valid = Duration::from_secs(30);
    for invalid in [
        Duration::ZERO,
        Duration::from_millis(500),
        Duration::from_millis(1_500),
        Duration::from_secs(32_768),
    ] {
        for result in [
            TcpKeepaliveConfig::new(valid, invalid),
            TcpKeepaliveConfig::new(invalid, valid),
        ] {
            assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidInput);
        }
    }
    assert!(TcpKeepaliveConfig::new(Duration::from_secs(1), Duration::from_secs(32_767)).is_ok());
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[test]
fn keepalive_updates_the_connected_socket() -> io::Result<()> {
    use std::net::{TcpListener, TcpStream};

    let listener = TcpListener::bind("127.0.0.1:0")?;
    let client = TcpStream::connect(listener.local_addr()?)?;
    let (_server, _) = listener.accept()?;
    let socket = socket2::SockRef::from(&client);
    let idle = Duration::from_secs(30);
    let interval = Duration::from_secs(5);

    TcpKeepaliveConfig::new(idle, interval)?.apply(&client)?;
    assert!(socket.keepalive()?);
    assert_eq!(socket.tcp_keepalive_time()?, idle);
    assert_eq!(socket.tcp_keepalive_interval()?, interval);
    Ok(())
}
