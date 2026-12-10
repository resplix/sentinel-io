use sentinel_io::{DiskSpaceEvent, DiskSpaceSample};

#[test]
fn disk_pressure_includes_the_threshold_and_zero_available_space() {
    let sample = DiskSpaceSample {
        available_bytes: 100,
    };
    assert_eq!(sample.low_space(99), None);
    assert_eq!(
        sample.low_space(100),
        Some(DiskSpaceEvent {
            available_bytes: 100,
            minimum_available_bytes: 100,
        })
    );
    let full = DiskSpaceSample { available_bytes: 0 };
    assert!(full.low_space(0).is_some());
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[test]
fn reads_available_bytes_for_an_existing_directory() -> std::io::Result<()> {
    let directory = std::env::current_dir()?;
    let sample = DiskSpaceSample::read(directory)?;
    assert_eq!(
        sample.low_space(u64::MAX).unwrap().available_bytes,
        sample.available_bytes
    );
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[test]
fn disk_sampling_rejects_a_path_with_an_interior_nul() {
    let error = DiskSpaceSample::read("some\0directory").unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}
