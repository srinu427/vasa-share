use std::{io, net::UdpSocket};

pub struct Client {
    server_ip: String,
    socket: UdpSocket,
}

impl Client {
    pub fn new(server_ip: String, socket: UdpSocket) -> Self {
        Self { server_ip, socket }
    }

    pub fn whoami(&self) -> io::Result<String> {
        self.socket.send_to(b"WHOAMI", &self.server_ip)?;
        let mut buf = [0u8; 1500];
        let len = self.socket.recv(&mut buf)?;
        Ok(String::from_utf8_lossy(&buf[..len]).to_string())
    }

    pub fn announce(&mut self) -> io::Result<String> {
        self.socket.send_to(b"ANNOUNCE", &self.server_ip)?;
        let mut buf = [0u8; 1500];
        let len = self.socket.recv(&mut buf)?;
        let resp_str = String::from_utf8_lossy(&buf[..len]);
        if resp_str.starts_with("OK ") {
            let room_id = resp_str[3..].to_string();
            Ok(room_id)
        } else if resp_str.starts_with("ERR ") {
            let err_str = &resp_str[4..];
            if err_str.starts_with("ROOMS_FULL") {
                Err(io::Error::new(io::ErrorKind::StorageFull, err_str))
            } else {
                Err(io::Error::new(io::ErrorKind::Other, err_str))
            }
        } else {
            Err(io::Error::new(io::ErrorKind::Other, "Unknown Response"))
        }
    }

    pub fn join_room(&mut self, room_id: &str) -> io::Result<String> {
        self.socket
            .send_to(&format!("JOINROOM {room_id}").into_bytes(), &self.server_ip)?;
        let mut buf = [0u8; 1500];
        let len = self.socket.recv(&mut buf)?;
        let resp_str = String::from_utf8_lossy(&buf[..len]);
        if resp_str.starts_with("OK ") {
            let owner_addr = resp_str[3..].to_string();
            Ok(owner_addr)
        } else if resp_str.starts_with("ERR ") {
            let err_str = &resp_str[4..];
            if err_str.starts_with("ROOM_ALREADY_CONNECTED") {
                Err(io::Error::new(io::ErrorKind::QuotaExceeded, err_str))
            } else if err_str.starts_with("ROOM_NOT_FOUND") {
                Err(io::Error::new(io::ErrorKind::NotFound, err_str))
            } else {
                Err(io::Error::new(io::ErrorKind::Other, err_str))
            }
        } else {
            Err(io::Error::new(io::ErrorKind::Other, "Unknown Response"))
        }
    }

    pub fn client_addr(&mut self) -> io::Result<Option<String>> {
        self.socket.send_to(b"CLIENTADDR", &self.server_ip)?;
        let mut buf = [0u8; 1500];
        let len = self.socket.recv(&mut buf)?;
        let resp_str = String::from_utf8_lossy(&buf[..len]);
        if resp_str.starts_with("OK ") {
            let client_addr = resp_str[3..].to_string();
            if client_addr.is_empty() {
                Ok(None)
            } else {
                Ok(Some(client_addr))
            }
        } else if resp_str.starts_with("ERR ") {
            let err_str = &resp_str[4..];
            if err_str.starts_with("NO_ANNOUNCE_FORM_USER") {
                Err(io::Error::new(io::ErrorKind::NotFound, err_str))
            } else if err_str.starts_with("ROOM_EXPIRED") {
                Err(io::Error::new(io::ErrorKind::TimedOut, err_str))
            } else if err_str.starts_with("NO_CLIENT") {
                Ok(None)
            } else {
                Err(io::Error::new(io::ErrorKind::Other, err_str))
            }
        } else {
            Err(io::Error::new(io::ErrorKind::Other, "Unknown Response"))
        }
    }
}
