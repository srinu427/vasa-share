use std::net::SocketAddr;
use std::net::UdpSocket;

fn main() -> std::io::Result<()> {
    env_logger::init();
    let socket = UdpSocket::bind("0.0.0.0:5005")?;

    let mut buf = [0u8; 1500]; // 1500 bytes covers standard Ethernet MTU

    println!("Starting listening...");
    loop {
        let (len, addr): (usize, SocketAddr) = socket.recv_from(&mut buf)?;

        let payload = String::from_utf8_lossy(&buf[..len]);

        log::info!("Recieved request from {}, with payload {}", addr, payload);

        let data = format!("{}:{}", addr.ip(), addr.port());

        // Reply directly to the client's IP and port
        if let Err(e) = socket.send_to(&data.as_bytes(), addr) {
            log::warn!("Failed to send reply to {addr}: {e}");
        }
    }
}
