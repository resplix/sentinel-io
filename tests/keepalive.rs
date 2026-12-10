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
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        assert_eq!(socket.tcp_keepalive_time()?, idle);
        assert_eq!(socket.tcp_keepalive_interval()?, interval);
    }
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::Networking::WinSock::{TCP_KEEPIDLE, TCP_KEEPINTVL};

        assert_eq!(winsock_keepalive_seconds(&client, TCP_KEEPIDLE)?, idle);
        assert_eq!(winsock_keepalive_seconds(&client, TCP_KEEPINTVL)?, interval);
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn winsock_keepalive_seconds(stream: &std::net::TcpStream, option: i32) -> io::Result<Duration> {
    use std::os::windows::io::AsRawSocket;
    use windows_sys::Win32::Networking::WinSock::{
        IPPROTO_TCP, SOCKET, SOCKET_ERROR, WSAGetLastError, getsockopt,
    };

    let mut seconds = 0_u32;
    let mut len = size_of::<u32>() as i32;
    // SAFETY: The stream keeps the handle open. Winsock writes into a DWORD
    // output buffer and updates its length.
    let result = unsafe {
        getsockopt(
            stream.as_raw_socket() as SOCKET,
            IPPROTO_TCP,
            option,
            (&raw mut seconds).cast(),
            &mut len,
        )
    };
    if result == SOCKET_ERROR {
        // SAFETY: Read the error from the calling thread immediately.
        return Err(io::Error::from_raw_os_error(unsafe { WSAGetLastError() }));
    }
    assert_eq!(len as usize, size_of::<u32>());
    Ok(Duration::from_secs(u64::from(seconds)))
}
