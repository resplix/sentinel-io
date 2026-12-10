use std::{fs, io, path::Path};

use crate::MemorySample;

pub(crate) fn memory_sample() -> io::Result<MemorySample> {
    match fs::read_to_string("/proc/pressure/memory") {
        Ok(content) => parse_psi(&content),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Err(io::Error::new(io::ErrorKind::Unsupported, error))
        }
        Err(error) => Err(error),
    }
}

pub(crate) fn cgroup_memory_sample(directory: &Path) -> io::Result<MemorySample> {
    parse_psi(&fs::read_to_string(directory.join("memory.pressure"))?)
}

fn parse_psi(content: &str) -> io::Result<MemorySample> {
    let mut some = None;
    let mut full = None;

    for line in content.lines() {
        let mut fields = line.split_whitespace();
        let (record, slot) = match fields.next() {
            Some("some") => ("some", &mut some),
            Some("full") => ("full", &mut full),
            _ => continue,
        };
        let percent = fields
            .find_map(|field| field.strip_prefix("avg10="))
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| (0.0..=100.0).contains(value))
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid PSI {record} avg10"),
                )
            })?;
        if slot.replace(percent).is_some() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("duplicate PSI {record} record"),
            ));
        }
    }

    let (some_avg10_percent, full_avg10_percent) = some.zip(full).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "missing PSI some or full record",
        )
    })?;
    Ok(MemorySample::LinuxPsi {
        some_avg10_percent,
        full_avg10_percent,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_kernel_psi_records() {
        let sample = parse_psi("some avg10=5.25 avg60=1.01 avg300=1.20 total=842\nfull avg10=0.28 avg60=0.01 avg300=0.00 total=31\n").unwrap();
        assert_eq!(
            sample,
            MemorySample::LinuxPsi {
                some_avg10_percent: 5.25,
                full_avg10_percent: 0.28
            }
        );
    }

    #[test]
    fn rejects_missing_duplicate_and_invalid_records() {
        for input in [
            "some avg10=1.00",
            "some avg10=1\nsome avg10=2\nfull avg10=0",
            "some avg10=NaN\nfull avg10=0",
            "some avg10=1\nfull avg10=101",
            "some avg60=1\nfull avg10=0",
        ] {
            assert_eq!(
                parse_psi(input).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
        }
    }
}
