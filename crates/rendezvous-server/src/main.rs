use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::UdpSocket;
use tokio::sync::Semaphore;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let socket = Arc::new(UdpSocket::bind("0.0.0.0:5005").await?);

    let max_workers = Arc::new(Semaphore::new(1000));

    let mut buf = [0u8; 1500]; // 1500 bytes covers standard Ethernet MTU

    loop {
        let (len, addr): (usize, SocketAddr) = socket.recv_from(&mut buf).await?;

        let payload = buf[..len].to_vec();

        let permit = max_workers
            .clone()
            .acquire_owned()
            .await
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::BrokenPipe, e));

        let socket_clone = socket.clone();

        tokio::spawn(async move {
            handle_packet(socket_clone, payload, addr).await;
            drop(permit);
        });
    }
}

async fn handle_packet(socket: Arc<UdpSocket>, data: Vec<u8>, addr: SocketAddr) {
    log::info!(
        "Worker handling {} bytes from {}:{}",
        data.len(),
        addr.ip(),
        addr.port()
    );

    // Example: Simulate async DB/network I/O without blocking other UDP packets
    // tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    // Reply directly to the client's IP and port
    if let Err(e) = socket.send_to(&data, addr).await {
        log::warn!("Failed to send reply to {addr}: {e}");
    }
}
