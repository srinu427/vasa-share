use std::net::SocketAddr;
use std::net::UdpSocket;
use std::time::Duration;

use crate::room::RoomManager;

mod room;

fn handle_request(addr: &SocketAddr, payload: &[u8], room_manager: &mut RoomManager) -> Vec<u8> {
    let payload_str = String::from_utf8_lossy(payload);
    log::info!(
        "Recieved request from {}, with payload {}",
        addr,
        payload_str,
    );
    let addr_str = format!("{}:{}", addr.ip(), addr.port());
    if payload_str.starts_with("WHOAMI") {
        addr_str.into_bytes()
    } else if payload_str.starts_with("ANNOUNCE") {
        match room_manager.add_announce(&addr_str) {
            Some(room_id) => format!("OK {room_id}").into_bytes(),
            None => b"ERR ROOMS_FULL".to_vec(),
        }
    } else if payload_str.starts_with("JOINROOM ") {
        let room_id = &payload_str[9..];
        match room_manager.register_client(room_id, &addr_str) {
            Ok(owner_addr) => format!("OK {owner_addr}").into_bytes(),
            Err(e) => format!("ERR {e}").into_bytes(),
        }
    } else if payload_str.starts_with("CLIENTADDR ") {
        match room_manager.get_client_addr(&addr_str) {
            Ok(client_addr) => format!("OK {client_addr}").into_bytes(),
            Err(e) => format!("ERR {e}").into_bytes(),
        }
    } else {
        vec![]
    }
}

fn main() -> std::io::Result<()> {
    env_logger::init();
    let socket = UdpSocket::bind("0.0.0.0:5005")?;
    socket.set_read_timeout(Some(Duration::from_secs(5)))?;

    let mut buf = [0u8; 1500]; // 1500 bytes covers standard Ethernet MTU
    let mut room_manager = RoomManager::new(16);

    println!("Starting listening...");
    loop {
        room_manager.clean_rooms();
        let (len, addr): (usize, SocketAddr) = socket.recv_from(&mut buf)?;

        let data = handle_request(&addr, &buf[..len], &mut room_manager);

        if data.len() > 0 {
            // Reply directly to the client's IP and port
            if let Err(e) = socket.send_to(&data, addr) {
                log::warn!("Failed to send reply to {addr}: {e}");
            }
        }
    }
}
