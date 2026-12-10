use std::{io, mem::MaybeUninit, net::TcpStream, num::NonZeroU32, os::fd::AsRawFd, time::Duration};

use crate::TcpSample;

pub(crate) fn tcp_sample(stream: &TcpStream) -> io::Result<TcpSample> {
    let mut info = MaybeUninit::<libc::tcp_connection_info>::zeroed();
    let mut len = size_of::<libc::tcp_connection_info>() as libc::socklen_t;

    // SAFETY: The stream keeps the fd open. The kernel receives writable,
    // suitably aligned storage and the size it may write.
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

    let required_len =
        std::mem::offset_of!(libc::tcp_connection_info, tcpi_txretransmitbytes) + size_of::<u64>();
    if (len as usize) < required_len {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "TCP_CONNECTION_INFO response is too short for the required counters",
        ));
    }

    // SAFETY: The returned prefix includes both fields we read. The kernel
    // may return more or less of the struct, so only read those fields.
    let (retransmitted_bytes, rtt_ms) = unsafe {
        let info = info.as_ptr();
        (
            (&raw const (*info).tcpi_txretransmitbytes).read(),
            (&raw const (*info).tcpi_srtt).read(),
        )
    };

    Ok(TcpSample {
        retransmitted_bytes: Some(retransmitted_bytes),
        smoothed_rtt: NonZeroU32::new(rtt_ms).map(|ms| Duration::from_millis(u64::from(ms.get()))),
        ..TcpSample::default()
    })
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
