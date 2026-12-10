use std::{
    io,
    sync::atomic::{AtomicU8, Ordering},
};

/// The first shutdown request received by the process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ShutdownSignal {
    /// SIGINT on Linux/macOS or Ctrl+C on Windows.
    Interrupt = 1,
    /// SIGTERM on Linux/macOS.
    Terminate = 2,
    /// Ctrl+Break on Windows.
    ConsoleBreak = 3,
}

static FIRST_SIGNAL: AtomicU8 = AtomicU8::new(0);
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
static INSTALLED: std::sync::Mutex<bool> = std::sync::Mutex::new(false);

/// A handle to the process-wide shutdown signal state.
#[derive(Debug, Clone, Copy)]
pub struct ShutdownSignals {
    _private: (),
}

impl ShutdownSignals {
    /// Installs process-wide handlers on Linux, macOS, or Windows.
    ///
    /// Install at startup when this application owns shutdown handling.
    /// On Linux/macOS, installation requires default SIGINT and SIGTERM
    /// handlers. On Windows, this registers a console Ctrl+C/Ctrl+Break
    /// handler. Successful calls share the same latch for the process
    /// lifetime. Dropping a handle does not uninstall the handlers.
    pub fn install() -> io::Result<Self> {
        #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
        {
            let mut installed = INSTALLED
                .lock()
                .map_err(|_| io::Error::other("shutdown handler installation lock is poisoned"))?;
            if !*installed {
                crate::platform::install_shutdown_handlers()?;
                *installed = true;
            }
            Ok(Self { _private: () })
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "shutdown signals require Linux, macOS, or Windows",
            ))
        }
    }

    /// Returns the first request, if one arrived. Reading does not clear it.
    pub fn received(&self) -> Option<ShutdownSignal> {
        match FIRST_SIGNAL.load(Ordering::Relaxed) {
            1 => Some(ShutdownSignal::Interrupt),
            2 => Some(ShutdownSignal::Terminate),
            3 => Some(ShutdownSignal::ConsoleBreak),
            _ => None,
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub(crate) fn record(signal: ShutdownSignal) {
    let _ = FIRST_SIGNAL.compare_exchange(0, signal as u8, Ordering::Relaxed, Ordering::Relaxed);
}
