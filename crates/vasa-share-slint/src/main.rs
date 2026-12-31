// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{error::Error, io, net::UdpSocket, time::Duration};

use slint::SharedString;

slint::include_modules!();

const VSP_PORT: u32 = 5005;

fn get_vsp_ip() -> io::Result<String> {
    let socket = UdpSocket::bind(format!("0.0.0.0:{VSP_PORT}"))?;
    socket.set_read_timeout(Some(Duration::from_secs(3)))?;
    socket.set_write_timeout(Some(Duration::from_secs(3)))?;
    socket.send_to(b"WHOAMI", "16.4.42.43:5005")?;
    let mut buf = [0u8; 1500];
    let len = socket.recv(&mut buf)?;
    Ok(String::from_utf8_lossy(&buf[0..len]).to_string())
}

fn main() -> Result<(), Box<dyn Error>> {
    let ui = AppWindow::new()?;

    let ui_handle = ui.as_weak();
    ui.on_request_refresh_ip(move || {
        let ui = ui_handle.unwrap();
        let text = match get_vsp_ip() {
            Ok(ip) => format!("Current VSP Addr: {ip}"),
            Err(e) => format!("Error getting VSP Addr: {e:?}"),
        };
        ui.set_ip_addr_pub(SharedString::from(text));
    });

    ui.run()?;

    Ok(())
}
