use std::{io, net::TcpStream, num::NonZeroU32, os::fd::AsRawFd, time::Duration};

use crate::TcpSample;

// The public XNU TCP_CONNECTION_INFO layout packs the TCP Fast Open flags
// into one u32. Read only the documented prefix through txretransmitbytes.
const SRTT_OFFSET: usize = 44;
const TX_RETRANSMIT_BYTES_OFFSET: usize = 72;
const TCP_INFO_PREFIX_LEN: usize = TX_RETRANSMIT_BYTES_OFFSET + size_of::<u64>();

pub(crate) fn tcp_sample(stream: &TcpStream) -> io::Result<TcpSample> {
    let mut info = [0_u8; TCP_INFO_PREFIX_LEN];
    let mut len = info.len() as libc::socklen_t;

    // SAFETY: The stream keeps the fd open, the byte buffer is writable for
    // the supplied length, and the kernel copies the prefix into the buffer.
    let result = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::IPPROTO_TCP,
            libc::TCP_CONNECTION_INFO,
            info.as_mut_ptr().cast(),
            &mut len,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    if (len as usize) < TCP_INFO_PREFIX_LEN {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "TCP_CONNECTION_INFO response is too short for the required counters",
        ));
    }
    Ok(decode_tcp_sample(&info))
}

fn decode_tcp_sample(info: &[u8; TCP_INFO_PREFIX_LEN]) -> TcpSample {
    let mut rtt_ms = [0; size_of::<u32>()];
    rtt_ms.copy_from_slice(&info[SRTT_OFFSET..SRTT_OFFSET + size_of::<u32>()]);
    let mut retransmitted = [0; size_of::<u64>()];
    retransmitted.copy_from_slice(&info[TX_RETRANSMIT_BYTES_OFFSET..]);

    TcpSample {
        retransmitted_bytes: Some(u64::from_ne_bytes(retransmitted)),
        smoothed_rtt: NonZeroU32::new(u32::from_ne_bytes(rtt_ms))
            .map(|ms| Duration::from_millis(u64::from(ms.get()))),
        ..TcpSample::default()
    }
}

#[cfg(test)]
mod tcp_tests {
    use super::*;

    #[test]
    fn decodes_the_darwin_tcp_info_prefix() {
        let mut info = [0_u8; 80];
        info[44..48].copy_from_slice(&7_u32.to_ne_bytes());
        info[72..80].copy_from_slice(&5_000_000_000_u64.to_ne_bytes());

        let sample = decode_tcp_sample(&info);
        assert_eq!(sample.smoothed_rtt, Some(Duration::from_millis(7)));
        assert_eq!(sample.retransmitted_bytes, Some(5_000_000_000));
    }
}

pub(crate) fn memory_sample() -> io::Result<crate::MemorySample> {
    use crate::{MacosMemoryPressure, MemorySample};

    const NORMAL: u32 = 1;
    const WARNING: u32 = 2;
    const CRITICAL: u32 = 4;

    let mut level = 0_u32;
    let mut len = size_of::<u32>();
    // SAFETY: The name is NUL-terminated. The output buffer is writable for
    // len bytes. A null input pointer and zero input size request a read.
    let status = unsafe {
        libc::sysctlbyname(
            c"kern.memorystatus_vm_pressure_level".as_ptr(),
            (&raw mut level).cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if status != 0 {
        return Err(io::Error::last_os_error());
    }
    if len != size_of::<u32>() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid macOS memory pressure response length",
        ));
    }
    let level = match level {
        NORMAL => MacosMemoryPressure::Normal,
        WARNING => MacosMemoryPressure::Warning,
        CRITICAL => MacosMemoryPressure::Critical,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unrecognized macOS memory pressure level",
            ));
        }
    };
    Ok(MemorySample::Macos { level })
}
