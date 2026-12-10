use sentinel_io::{MacosMemoryPressure, MemoryEvent, MemoryProbe, MemorySample, MemoryTrigger};

fn psi(some_avg10_percent: f64, full_avg10_percent: f64) -> MemorySample {
    MemorySample::LinuxPsi {
        some_avg10_percent,
        full_avg10_percent,
    }
}

#[test]
fn linux_psi_thresholds_are_independent_and_full_stalls_take_precedence() {
    let probe = MemoryProbe::new(Some(10.0), Some(5.0)).unwrap();
    assert_eq!(probe.observe(psi(9.99, 4.99)), None);
    assert_eq!(
        probe.observe(psi(10.0, 4.99)),
        Some(MemoryEvent {
            sample: psi(10.0, 4.99),
            trigger: MemoryTrigger::LinuxSome {
                threshold_percent: 10.0
            },
        })
    );
    assert_eq!(
        probe.observe(psi(10.0, 5.0)),
        Some(MemoryEvent {
            sample: psi(10.0, 5.0),
            trigger: MemoryTrigger::LinuxFull {
                threshold_percent: 5.0
            },
        })
    );
    assert_eq!(MemoryProbe::default().observe(psi(100.0, 100.0)), None);
}

#[test]
fn invalid_linux_psi_thresholds_are_rejected() {
    for invalid in [f64::NAN, f64::INFINITY, -1.0, 101.0] {
        assert!(MemoryProbe::new(Some(invalid), None).is_err());
        assert!(MemoryProbe::new(None, Some(invalid)).is_err());
    }
}

#[test]
fn native_pressure_conditions_emit_without_psi_thresholds() {
    let probe = MemoryProbe::default();
    for (sample, trigger) in [
        (
            MemorySample::Macos {
                level: MacosMemoryPressure::Warning,
            },
            MemoryTrigger::MacosWarning,
        ),
        (
            MemorySample::Macos {
                level: MacosMemoryPressure::Critical,
            },
            MemoryTrigger::MacosCritical,
        ),
        (
            MemorySample::Windows { low_memory: true },
            MemoryTrigger::WindowsLowMemory,
        ),
    ] {
        assert_eq!(probe.observe(sample), Some(MemoryEvent { sample, trigger }));
    }
    assert_eq!(
        probe.observe(MemorySample::Macos {
            level: MacosMemoryPressure::Normal
        }),
        None
    );
    assert_eq!(
        probe.observe(MemorySample::Windows { low_memory: false }),
        None
    );
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[test]
fn samples_system_memory_pressure() -> std::io::Result<()> {
    let sample = MemorySample::read();

    #[cfg(target_os = "linux")]
    if matches!(&sample, Err(error) if error.kind() == std::io::ErrorKind::Unsupported) {
        return Ok(());
    }

    let sample = sample?;
    #[cfg(target_os = "linux")]
    assert!(matches!(sample, MemorySample::LinuxPsi { .. }));
    #[cfg(target_os = "macos")]
    assert!(matches!(sample, MemorySample::Macos { .. }));
    #[cfg(target_os = "windows")]
    assert!(matches!(sample, MemorySample::Windows { .. }));

    Ok(())
}
