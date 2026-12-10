use std::io;

/// Memory pressure reported by macOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacosMemoryPressure {
    Normal,
    Warning,
    Critical,
}

/// One reading from the operating system's memory pressure interface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MemorySample {
    /// Percent of time during the kernel's 10-second PSI averaging window.
    LinuxPsi {
        /// At least one task was stalled on memory.
        some_avg10_percent: f64,
        /// All non-idle tasks were stalled on memory at the same time.
        full_avg10_percent: f64,
    },
    Macos {
        level: MacosMemoryPressure,
    },
    /// Whether the Windows low-physical-memory condition is active.
    Windows {
        low_memory: bool,
    },
}

impl MemorySample {
    /// Reads system-wide memory pressure on Linux, macOS, or Windows.
    ///
    /// Linux requires kernel PSI. If the PSI interface is absent, this returns
    /// [`io::ErrorKind::Unsupported`].
    pub fn read() -> io::Result<Self> {
        #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
        {
            crate::platform::memory_sample()
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "memory pressure sampling requires Linux, macOS, or Windows",
            ))
        }
    }

    /// Reads PSI for an explicitly chosen Linux cgroup v2 directory.
    #[cfg(target_os = "linux")]
    pub fn read_cgroup(directory: impl AsRef<std::path::Path>) -> io::Result<Self> {
        crate::platform::cgroup_memory_sample(directory.as_ref())
    }
}

/// Why a memory sample was classified as pressure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MemoryTrigger {
    LinuxSome { threshold_percent: f64 },
    LinuxFull { threshold_percent: f64 },
    MacosWarning,
    MacosCritical,
    WindowsLowMemory,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MemoryEvent {
    pub sample: MemorySample,
    pub trigger: MemoryTrigger,
}

/// Classifies memory samples. Linux PSI thresholds use percentages from
/// zero through 100. macOS and Windows use the OS-reported pressure condition.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct MemoryProbe {
    some_avg10_percent: Option<f64>,
    full_avg10_percent: Option<f64>,
}

impl MemoryProbe {
    /// Enables a Linux event for each supplied PSI threshold. The default
    /// probe evaluates native macOS and Windows pressure only.
    ///
    /// Returns [`io::ErrorKind::InvalidInput`] for a threshold outside
    /// `0.0..=100.0`, or for a non-finite value.
    pub fn new(
        some_avg10_percent: Option<f64>,
        full_avg10_percent: Option<f64>,
    ) -> io::Result<Self> {
        if [some_avg10_percent, full_avg10_percent]
            .into_iter()
            .flatten()
            .any(|percent| !(0.0..=100.0).contains(&percent))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "PSI thresholds must be finite percentages between 0 and 100",
            ));
        }
        Ok(Self {
            some_avg10_percent,
            full_avg10_percent,
        })
    }

    /// Reads and evaluates the system-wide sample.
    pub fn poll(&self) -> io::Result<Option<MemoryEvent>> {
        Ok(self.observe(MemorySample::read()?))
    }

    /// Evaluates a sample. At most one event is returned per sample, with
    /// Linux full stalls taking precedence when both thresholds are met.
    pub fn observe(&self, sample: MemorySample) -> Option<MemoryEvent> {
        let trigger = match sample {
            MemorySample::LinuxPsi {
                some_avg10_percent,
                full_avg10_percent,
            } => {
                if let Some(threshold_percent) = self
                    .full_avg10_percent
                    .filter(|threshold| full_avg10_percent >= *threshold)
                {
                    MemoryTrigger::LinuxFull { threshold_percent }
                } else {
                    let threshold_percent = self
                        .some_avg10_percent
                        .filter(|threshold| some_avg10_percent >= *threshold)?;
                    MemoryTrigger::LinuxSome { threshold_percent }
                }
            }
            MemorySample::Macos {
                level: MacosMemoryPressure::Warning,
            } => MemoryTrigger::MacosWarning,
            MemorySample::Macos {
                level: MacosMemoryPressure::Critical,
            } => MemoryTrigger::MacosCritical,
            MemorySample::Windows { low_memory: true } => MemoryTrigger::WindowsLowMemory,
            MemorySample::Macos {
                level: MacosMemoryPressure::Normal,
            }
            | MemorySample::Windows { low_memory: false } => return None,
        };

        Some(MemoryEvent { sample, trigger })
    }
}
