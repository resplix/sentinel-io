use std::num::NonZeroU64;

use sentinel_io::{TcpEvent, TcpMetric, TcpSample, TcpThresholds};

#[test]
fn packet_counters_emit_at_their_thresholds() {
    let threshold = NonZeroU64::new(3).unwrap();
    let thresholds = TcpThresholds {
        unacked_packets: Some(threshold),
        retransmitted_packets_per_sample: Some(threshold),
        ..TcpThresholds::default()
    };
    let previous = Some(TcpSample {
        retransmitted_packets: Some(10),
        ..TcpSample::default()
    });
    let below = TcpSample {
        unacked_packets: Some(2),
        retransmitted_packets: Some(12),
        ..TcpSample::default()
    };
    let at = TcpSample {
        unacked_packets: Some(3),
        retransmitted_packets: Some(13),
        ..TcpSample::default()
    };

    assert_eq!(thresholds.events(previous, below).next(), None);
    assert_eq!(
        thresholds.events(previous, at).collect::<Vec<_>>(),
        [
            TcpEvent {
                metric: TcpMetric::UnackedPackets,
                count: 3,
                threshold
            },
            TcpEvent {
                metric: TcpMetric::RetransmittedPackets,
                count: 3,
                threshold
            },
        ]
    );
}

#[test]
fn byte_samples_do_not_produce_packet_events() {
    let threshold = NonZeroU64::new(1_024).unwrap();
    let thresholds = TcpThresholds {
        unacked_packets: Some(NonZeroU64::MIN),
        retransmitted_packets_per_sample: Some(NonZeroU64::MIN),
        unacked_bytes: Some(threshold),
        retransmitted_bytes_per_sample: Some(threshold),
    };
    let previous = TcpSample {
        retransmitted_bytes: Some(5_000_000_000),
        ..TcpSample::default()
    };
    let current = TcpSample {
        unacked_bytes: Some(2_048),
        retransmitted_bytes: Some(5_000_001_024),
        ..TcpSample::default()
    };

    assert_eq!(
        thresholds
            .events(Some(previous), current)
            .collect::<Vec<_>>(),
        [
            TcpEvent {
                metric: TcpMetric::UnackedBytes,
                count: 2_048,
                threshold
            },
            TcpEvent {
                metric: TcpMetric::RetransmittedBytes,
                count: 1_024,
                threshold
            },
        ]
    );
    assert_eq!(
        thresholds.events(None, current).collect::<Vec<_>>(),
        [TcpEvent {
            metric: TcpMetric::UnackedBytes,
            count: 2_048,
            threshold
        }]
    );
}

#[test]
fn retransmissions_require_two_available_samples_and_an_increase() {
    let thresholds = TcpThresholds {
        retransmitted_packets_per_sample: Some(NonZeroU64::MIN),
        retransmitted_bytes_per_sample: Some(NonZeroU64::MIN),
        ..TcpThresholds::default()
    };
    let current = TcpSample {
        retransmitted_packets: Some(50),
        retransmitted_bytes: Some(2_000),
        ..TcpSample::default()
    };
    let reset = TcpSample {
        retransmitted_packets: Some(u64::MAX),
        retransmitted_bytes: Some(u64::MAX),
        ..TcpSample::default()
    };

    for previous in [None, Some(TcpSample::default()), Some(current), Some(reset)] {
        assert_eq!(thresholds.events(previous, current).next(), None);
    }
    assert_eq!(
        thresholds
            .events(Some(current), TcpSample::default())
            .next(),
        None
    );
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[test]
fn samples_connected_loopback_sockets() -> std::io::Result<()> {
    use std::net::{TcpListener, TcpStream};

    let listener = TcpListener::bind("127.0.0.1:0")?;
    let client = TcpStream::connect(listener.local_addr()?)?;
    let (server, _) = listener.accept()?;

    for stream in [client, server] {
        let sample = TcpSample::read(&stream)?;
        #[cfg(target_os = "linux")]
        {
            assert!(sample.unacked_packets.is_some());
            assert!(sample.retransmitted_packets.is_some());
        }
        #[cfg(target_os = "macos")]
        {
            assert!(sample.retransmitted_bytes.is_some());
            assert_eq!(sample.unacked_bytes, None);
        }
        #[cfg(target_os = "windows")]
        {
            assert!(sample.unacked_bytes.is_some());
            assert!(sample.retransmitted_bytes.is_some());
        }
    }
    Ok(())
}
