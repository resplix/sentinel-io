use std::{io, mem::MaybeUninit, os::fd::AsRawFd};

use crate::TcpSample;

pub(crate) fn tcp_sample(stream: &std::net::TcpStream) -> io::Result<TcpSample> {
    let mut info = MaybeUninit::<libc::tcp_info>::zeroed();
    let mut len = size_of::<libc::tcp_info>() as libc::socklen_t;

    // SAFETY: The stream keeps the fd open. Both output pointers are valid for
    // the supplied length, and the kernel writes a TCP_INFO prefix.
    let result = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::IPPROTO_TCP,
            libc::TCP_INFO,
            info.as_mut_ptr().cast(),
            &mut len,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }

    let required_len = std::mem::offset_of!(libc::tcp_info, tcpi_total_retrans) + size_of::<u32>();
    if (len as usize) < required_len {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "TCP_INFO response is too short for the required counters",
        ));
    }

    // SAFETY: tcp_info contains integer fields. The returned prefix includes
    // every field we read, and zero initialization covers any remaining fields.
    let info = unsafe { info.assume_init() };
    Ok(TcpSample {
        unacked_packets: Some(u64::from(info.tcpi_unacked)),
        retransmitted_packets: Some(u64::from(info.tcpi_total_retrans)),
        smoothed_rtt: std::num::NonZeroU32::new(info.tcpi_rtt)
            .map(|micros| std::time::Duration::from_micros(u64::from(micros.get()))),
        ..TcpSample::default()
    })
}
