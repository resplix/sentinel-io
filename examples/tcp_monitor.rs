use std::{
    env,
    error::Error,
    net::{SocketAddr, TcpStream},
    thread,
    time::Duration,
};

use sentinel_io::{ShutdownSignals, TcpKeepaliveConfig, TcpSample};

fn main() -> Result<(), Box<dyn Error>> {
    let address: SocketAddr = env::args()
        .nth(1)
        .ok_or("usage: cargo run --example tcp_monitor -- IP:PORT")?
        .parse()?;
    let shutdown = ShutdownSignals::install()?;
    let stream = TcpStream::connect_timeout(&address, Duration::from_secs(5))?;
    TcpKeepaliveConfig::new(Duration::from_secs(30), Duration::from_secs(5))?.apply(&stream)?;

    while shutdown.received().is_none() {
        println!("{:?}", TcpSample::read(&stream)?);
        thread::sleep(Duration::from_secs(1));
    }
    Ok(())
}
