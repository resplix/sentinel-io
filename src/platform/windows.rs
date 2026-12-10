use std::{
    io,
    mem::MaybeUninit,
    net::TcpStream,
    num::NonZeroU32,
    os::windows::io::AsRawSocket,
    ptr::{from_ref, null_mut},
    time::Duration,
};

use windows_sys::Win32::Networking::WinSock::{
    SIO_TCP_INFO, SOCKET, SOCKET_ERROR, TCP_INFO_v0, WSAGetLastError, WSAIoctl,
};

use crate::TcpSample;

pub(crate) fn tcp_sample(stream: &TcpStream) -> io::Result<TcpSample> {
    let version = 0_u32;
    let mut info = MaybeUninit::<TCP_INFO_v0>::uninit();
    let mut len = 0;

    // SAFETY: The stream keeps the socket open. The input and output pointers
    // are valid for their sizes. Null overlap and callback make this synchronous.
    let result = unsafe {
        WSAIoctl(
            stream.as_raw_socket() as SOCKET,
            SIO_TCP_INFO,
            from_ref(&version).cast(),
            size_of::<u32>() as u32,
            info.as_mut_ptr().cast(),
            size_of::<TCP_INFO_v0>() as u32,
            &mut len,
            null_mut(),
            None,
        )
    };
    if result == SOCKET_ERROR {
        // SAFETY: This reads the calling thread's Winsock error immediately.
        return Err(io::Error::from_raw_os_error(unsafe { WSAGetLastError() }));
    }

    let required_len = std::mem::offset_of!(TCP_INFO_v0, BytesRetrans) + size_of::<u32>();
    if (len as usize) < required_len {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "SIO_TCP_INFO response is too short for the required counters",
        ));
    }

    // SAFETY: All three u32 fields lie within the reported bytes. Reading
    // only these fields avoids interpreting the foreign BOOLEAN as Rust bool.
    let (unacked_bytes, retransmitted_bytes, rtt_us) = unsafe {
        let info = info.as_ptr();
        (
            (&raw const (*info).BytesInFlight).read(),
            (&raw const (*info).BytesRetrans).read(),
            (&raw const (*info).RttUs).read(),
        )
    };

    Ok(TcpSample {
        unacked_bytes: Some(u64::from(unacked_bytes)),
        retransmitted_bytes: Some(u64::from(retransmitted_bytes)),
        smoothed_rtt: NonZeroU32::new(rtt_us).map(|us| Duration::from_micros(u64::from(us.get()))),
        ..TcpSample::default()
    })
}
