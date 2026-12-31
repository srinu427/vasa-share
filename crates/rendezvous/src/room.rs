use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct RoomDetails {
    pub owner_addr: String,
    pub client_addr: String,
    pub timestamp: Duration,
}

pub struct RoomManager {
    addr_room_map: HashMap<String, String>,
    rooms: HashMap<String, RoomDetails>,
    room_limit: usize,
    epoch: Instant,
    last_clean: Duration,
}

impl RoomManager {
    pub fn new(max_size: usize) -> Self {
        Self {
            addr_room_map: HashMap::with_capacity(max_size),
            rooms: HashMap::with_capacity(max_size),
            room_limit: max_size,
            epoch: Instant::now(),
            last_clean: Duration::from_secs(0),
        }
    }

    pub fn clean_rooms(&mut self) {
        let ts_now = self.epoch.elapsed();
        if self.last_clean > ts_now - Duration::from_secs(5) {
            return;
        }
        let ts_30s_ago = ts_now - Duration::from_secs(30);
        let old_rooms: Vec<_> = self
            .rooms
            .extract_if(|_, rd| rd.timestamp < ts_30s_ago)
            .collect();
        for (_, room_details) in old_rooms {
            self.addr_room_map.remove(&room_details.owner_addr);
        }
        self.last_clean = ts_now;
    }

    pub fn add_announce(&mut self, addr: &str) -> Option<String> {
        if self.rooms.len() >= self.room_limit {
            return None;
        }
        let timestamp = self.epoch.elapsed();
        let room_details = RoomDetails {
            owner_addr: addr.to_string(),
            client_addr: String::new(),
            timestamp,
        };
        let room_id = match self.addr_room_map.get(addr) {
            Some(room_id) => {
                self.rooms.insert(room_id.clone(), room_details);
                room_id.clone()
            }
            None => {
                let room_id = Uuid::new_v4().to_string();
                self.addr_room_map.insert(addr.to_string(), room_id.clone());
                self.rooms.insert(room_id.clone(), room_details);
                room_id
            }
        };
        return Some(room_id);
    }

    pub fn register_client(&mut self, room_id: &str, addr: &str) -> Result<String, String> {
        match self.rooms.get_mut(room_id) {
            Some(room_details) => {
                if room_details.client_addr.is_empty() {
                    room_details.client_addr = addr.to_string();
                    Ok(room_details.owner_addr.clone())
                } else {
                    Err("ROOM_ALREADY_CONNECTED".to_string())
                }
            }
            None => Err("ROOM_NOT_FOUND".to_string()),
        }
    }

    pub fn get_client_addr(&self, addr: &str) -> Result<String, String> {
        let Some(room_id) = self.addr_room_map.get(addr) else {
            return Err("NO_ANNOUNCE_FORM_USER".to_string());
        };
        let Some(room_details) = self.rooms.get(room_id) else {
            return Err("ROOM_EXPIRED".to_string());
        };
        if room_details.client_addr.is_empty() {
            Err("NO_CLIENT".to_string())
        } else {
            Ok(room_details.client_addr.clone())
        }
    }
}
