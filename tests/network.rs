use std::num::NonZeroU32;

use sentinel_io::{TcpEvent, TcpSample, TcpThresholds};

fn sample(unacked_packets: u32, total_retransmissions: u32) -> TcpSample {
    TcpSample {
        unacked_packets,
        total_retransmissions,
        smoothed_rtt: None,
    }
}

#[test]
fn counters_emit_at_their_thresholds() {
    let threshold = NonZeroU32::new(3).unwrap();
    let thresholds = TcpThresholds {
        unacked_packets: Some(threshold),
        retransmissions_per_sample: Some(threshold),
    };

    assert_eq!(
        thresholds.events(Some(sample(0, 10)), sample(2, 12)).next(),
        None
    );
    assert_eq!(
        thresholds
            .events(Some(sample(0, 10)), sample(3, 13))
            .collect::<Vec<_>>(),
        [
            TcpEvent::UnackedPackets {
                count: 3,
                threshold
            },
            TcpEvent::Retransmissions {
                count: 3,
                threshold
            },
        ]
    );
}

#[test]
fn retransmissions_require_a_baseline_and_a_counter_increase() {
    let thresholds = TcpThresholds {
        retransmissions_per_sample: NonZeroU32::new(1),
        ..TcpThresholds::default()
    };
    let current = sample(15, 50);

    for previous in [None, Some(sample(7, 50)), Some(sample(7, u32::MAX))] {
        assert_eq!(thresholds.events(previous, current).next(), None);
    }

    assert_eq!(
        thresholds.events(Some(sample(2, 50)), sample(2, 51)).next(),
        Some(TcpEvent::Retransmissions {
            count: 1,
            threshold: NonZeroU32::new(1).unwrap(),
        })
    );
}

#[test]
fn unacked_packets_can_emit_without_a_previous_sample() {
    let threshold = NonZeroU32::new(4).unwrap();
    let thresholds = TcpThresholds {
        unacked_packets: Some(threshold),
        ..TcpThresholds::default()
    };

    assert_eq!(
        thresholds.events(None, sample(5, 0)).next(),
        Some(TcpEvent::UnackedPackets {
            count: 5,
            threshold
        })
    );
}

#[cfg(target_os = "linux")]
#[test]
fn samples_a_connected_loopback_socket() -> std::io::Result<()> {
    use std::net::{TcpListener, TcpStream};

    let listener = TcpListener::bind("127.0.0.1:0")?;
    let client = TcpStream::connect(listener.local_addr()?)?;
    let (server, _) = listener.accept()?;

    TcpSample::read(&client)?;
    TcpSample::read(&server)?;
    Ok(())
}
