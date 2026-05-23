use std::net::{SocketAddr, UdpSocket};

use rosc::{OscMessage, OscPacket, OscType, encoder};

use crate::engine::Hap;

pub struct OscBridge {
    socket: UdpSocket,
    target: SocketAddr,
}

impl OscBridge {
    pub fn new(target: SocketAddr) -> std::io::Result<Self> {
        let socket = UdpSocket::bind("0.0.0.0:0")?;
        socket.set_nonblocking(true)?;
        Ok(Self { socket, target })
    }

    pub fn send_hap(&self, hap: &Hap) -> Result<(), String> {
        let msg = OscMessage {
            addr: "/play2".to_string(),
            args: vec![
                OscType::String("s".to_string()),
                OscType::String(hap.sample.clone()),
                OscType::String("delta".to_string()),
                OscType::Float(hap.time_offset.as_secs_f32()),
                OscType::String("sustain".to_string()),
                OscType::Float(hap.duration.as_secs_f32()),
            ],
        };

        let packet = OscPacket::Message(msg);
        let bytes = encoder::encode(&packet).map_err(|err| err.to_string())?;
        self.socket
            .send_to(&bytes, self.target)
            .map_err(|err| err.to_string())?;

        Ok(())
    }
}
