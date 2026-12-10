#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn unix_shutdown_signals_are_latched_and_reported_once() -> std::io::Result<()> {
    use std::{
        env, io,
        process::Command,
        thread,
        time::{Duration, Instant},
    };

    use sentinel_io::{ShutdownSignal, ShutdownSignals, WatchEvent, Watcher, WatcherConfig};

    const CHILD_SIGNAL: &str = "SENTINEL_TEST_CHILD_SIGNAL";
    if let Ok(name) = env::var(CHILD_SIGNAL) {
        let expected = if name == "INT" {
            ShutdownSignal::Interrupt
        } else {
            ShutdownSignal::Terminate
        };
        let signals = ShutdownSignals::install()?;
        assert_eq!(signals.received(), None);
        let mut watcher = Watcher::new(WatcherConfig::default());
        watcher.watch_shutdown(signals);
        let pid = std::process::id().to_string();
        assert!(
            Command::new("kill")
                .args(["-s", &name, &pid])
                .status()?
                .success()
        );

        let deadline = Instant::now() + Duration::from_secs(5);
        while signals.received().is_none() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(ShutdownSignals::install()?.received(), Some(expected));
        assert!(
            matches!(watcher.poll().as_slice(), [WatchEvent::Shutdown(signal)] if *signal == expected)
        );
        assert!(watcher.poll().is_empty());

        // A second, different signal must leave the original request latched.
        let second = if name == "INT" { "TERM" } else { "INT" };
        assert!(
            Command::new("kill")
                .args(["-s", second, &pid])
                .status()?
                .success()
        );
        assert_eq!(signals.received(), Some(expected));
        return Ok(());
    }

    for name in ["INT", "TERM"] {
        let output = Command::new(env::current_exe()?)
            .args([
                "--exact",
                "unix_shutdown_signals_are_latched_and_reported_once",
                "--nocapture",
            ])
            .env(CHILD_SIGNAL, name)
            .output()?;
        if !output.status.success() {
            return Err(io::Error::other(format!(
                "signal child failed for {name}: {}\n{}\n{}",
                output.status,
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )));
        }
    }
    Ok(())
}
