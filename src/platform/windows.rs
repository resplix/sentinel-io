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

pub(crate) fn memory_sample() -> io::Result<crate::MemorySample> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

    use windows_sys::Win32::System::Memory::{
        CreateMemoryResourceNotification, LowMemoryResourceNotification,
        QueryMemoryResourceNotification,
    };

    // SAFETY: This call takes a valid memory resource notification type.
    let handle = unsafe { CreateMemoryResourceNotification(LowMemoryResourceNotification) };
    if handle.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: The successful call returned an owned handle closed by CloseHandle.
    let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
    let mut low_memory = 0;
    // SAFETY: The handle remains live and the output is writable as a BOOL.
    if unsafe { QueryMemoryResourceNotification(handle.as_raw_handle(), &mut low_memory) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(crate::MemorySample::Windows {
        low_memory: low_memory != 0,
    })
}

pub(crate) fn disk_space_sample(directory: &std::path::Path) -> io::Result<crate::DiskSpaceSample> {
    use std::{
        os::windows::ffi::OsStrExt,
        path::{Component, Prefix},
    };

    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    let mut path: Vec<u16> = directory.as_os_str().encode_wide().collect();
    if path.is_empty() || path.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "directory must be nonempty and contain no NUL",
        ));
    }
    const BACKSLASH: u16 = b'\\' as u16;
    const SLASH: u16 = b'/' as u16;
    if matches!(directory.components().next(),
        Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::UNC(..) | Prefix::VerbatimUNC(..))
    ) {
        // The Windows API requires UNC names to end with a backslash.
        if path.last() == Some(&SLASH) {
            path.pop();
        }
        if path.last() != Some(&BACKSLASH) {
            path.push(BACKSLASH);
        }
    }
    path.push(0);
    let mut available_bytes = 0;
    // SAFETY: The path is NUL-terminated. The first output is writable and
    // the two unused outputs are optional.
    let status =
        unsafe { GetDiskFreeSpaceExW(path.as_ptr(), &mut available_bytes, null_mut(), null_mut()) };
    if status == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(crate::DiskSpaceSample { available_bytes })
}

pub(crate) fn install_shutdown_handlers() -> io::Result<()> {
    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;

    // SAFETY: The callback has the required ABI and remains valid for the
    // lifetime of the process.
    if unsafe { SetConsoleCtrlHandler(Some(console_interrupt), 1) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

extern "system" fn console_interrupt(event: u32) -> i32 {
    use crate::signal::{ShutdownSignal, record};
    use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, CTRL_C_EVENT};

    let signal = match event {
        CTRL_C_EVENT => ShutdownSignal::Interrupt,
        CTRL_BREAK_EVENT => ShutdownSignal::ConsoleBreak,
        _ => return 0,
    };
    record(signal);
    1
}

#[cfg(test)]
mod signal_tests {
    use super::*;
    use crate::{ShutdownSignal, ShutdownSignals};
    use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, CTRL_C_EVENT, CTRL_CLOSE_EVENT};

    #[test]
    fn console_interrupts_latch_the_first_request_and_leave_close_unhandled() -> io::Result<()> {
        let signals = ShutdownSignals::install()?;
        assert_eq!(console_interrupt(CTRL_CLOSE_EVENT), 0);
        assert_eq!(signals.received(), None);
        assert_eq!(console_interrupt(CTRL_BREAK_EVENT), 1);
        assert_eq!(console_interrupt(CTRL_C_EVENT), 1);
        assert_eq!(signals.received(), Some(ShutdownSignal::ConsoleBreak));
        Ok(())
    }
}
