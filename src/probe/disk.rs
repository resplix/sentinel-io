use std::{io, path::Path};

/// The filesystem space available for writes at the sampled directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskSpaceSample {
    pub available_bytes: u64,
}

/// Available space met or fell below the configured minimum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskSpaceEvent {
    pub available_bytes: u64,
    pub minimum_available_bytes: u64,
}

impl DiskSpaceSample {
    /// Samples the filesystem containing an existing directory on Linux,
    /// macOS, or Windows. Reports available space from the OS instead of total
    /// free space. The result is a point-in-time reading.
    pub fn read(directory: impl AsRef<Path>) -> io::Result<Self> {
        #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
        {
            crate::platform::disk_space_sample(directory.as_ref())
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            let _ = directory;
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "disk space sampling requires Linux, macOS, or Windows",
            ))
        }
    }

    /// Emits an event at or below the caller's configured minimum.
    pub fn low_space(&self, minimum_available_bytes: u64) -> Option<DiskSpaceEvent> {
        (self.available_bytes <= minimum_available_bytes).then_some(DiskSpaceEvent {
            available_bytes: self.available_bytes,
            minimum_available_bytes,
        })
    }
}
