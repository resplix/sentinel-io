use std::{ffi::CString, io, mem::MaybeUninit, os::unix::ffi::OsStrExt, path::Path};

use crate::DiskSpaceSample;

pub(crate) fn disk_space_sample(directory: &Path) -> io::Result<DiskSpaceSample> {
    let directory = CString::new(directory.as_os_str().as_bytes())?;
    let mut stats = MaybeUninit::<libc::statvfs>::uninit();

    // SAFETY: The path is NUL-terminated and stats is writable storage for
    // the filesystem statistics.
    if unsafe { libc::statvfs(directory.as_ptr(), stats.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }

    // SAFETY: A successful statvfs call initializes the statistics.
    let stats = unsafe { stats.assume_init() };
    let fragment_size = if stats.f_frsize == 0 {
        stats.f_bsize
    } else {
        stats.f_frsize
    };
    if fragment_size == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "filesystem reported a zero block size",
        ));
    }
    let available_bytes = u64::try_from(u128::from(stats.f_bavail) * u128::from(fragment_size))
        .map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "available disk space exceeds u64",
            )
        })?;
    Ok(DiskSpaceSample { available_bytes })
}
