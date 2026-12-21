//! Each delivery is a complete postcard message on one simulated socket.
use crate::{Check, Intent};
use proto::{
    WORLD_PROTOCOL_VERSION, WireError, WorldClientEnvelope as Frame, decode_world_client,
    encode_world_client,
};

pub struct Random(pub u64);

impl Random {
    // SplitMix64. Fixed width and independent of the host's pointer size.
    pub fn below(&mut self, bound: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (x ^ (x >> 31)) % bound
    }
}

#[derive(Clone)]
struct Packet {
    at: u64,
    peer: usize,
    generation: u32,
    bytes: Vec<u8>,
    original: Frame,
    copy: bool,
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Traffic {
    pub sent: u32,
    pub dropped: u32,
    pub reordered: u32,
    pub replayed: u32,
    pub stale_socket: u32,
    pub corrupt: u32,
    pub decoded: u32,
}

#[derive(Default)]
struct Socket {
    generation: u32,
    sent: u64,
    high: u64,
    // Independent oracle for accepted sequence IDs, including rejected commands.
    consumed: Vec<u64>,
}

pub struct Network {
    rng: Random,
    pub loss: u64,
    now: u64,
    sockets: [Socket; 2],
    queue: Vec<Packet>,
    pub traffic: Traffic,
}

impl Network {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Random(seed),
            loss: (seed - 1) % 16,
            now: 0,
            sockets: Default::default(),
            queue: Vec::new(),
            traffic: Traffic::default(),
        }
    }

    pub fn close(&mut self, peer: usize) {
        self.sockets[peer] = Socket {
            generation: self.sockets[peer].generation + 1,
            ..Socket::default()
        };
    }

    fn packet(&mut self, peer: usize, intent: Intent, delay: u64) -> Check<Packet> {
        let socket = &mut self.sockets[peer];
        socket.sent += 1;
        let original = Frame {
            version: WORLD_PROTOCOL_VERSION,
            seq: socket.sent,
            intent,
        };
        let bytes = encode_world_client(&original)?;
        assert!(bytes.len() <= 4096);
        Ok(Packet {
            at: self.now + delay,
            peer,
            generation: socket.generation,
            bytes,
            original,
            copy: false,
        })
    }

    // Scripted in-flight frames make a specific race reachable even at zero loss.
    pub fn delayed(&mut self, peer: usize, intent: Intent, delay: u64) -> Check {
        let packet = self.packet(peer, intent, delay)?;
        self.queue.push(packet);
        Ok(())
    }

    pub fn send(&mut self, peer: usize, intent: Intent) -> Check {
        let delay = self.rng.below(4);
        let mut packet = self.packet(peer, intent, delay)?;
        self.traffic.sent += 1;
        if self.rng.below(100) < self.loss {
            self.traffic.dropped += 1;
            return Ok(());
        }
        if self.rng.below(4) == 0 {
            let mut damaged = packet.clone();
            match self.rng.below(3) {
                0 => damaged.bytes.truncate(packet.bytes.len() - 1),
                1 => damaged.bytes.push(0),
                _ => damaged.bytes[0] = 0,
            }
            self.queue.push(damaged);
        }
        self.queue.push(packet.clone());
        if self.rng.below(3) == 0 {
            packet.copy = true;
            packet.at += self.rng.below(4);
            self.queue.push(packet);
        }
        Ok(())
    }

    pub fn pending(&self) -> bool {
        !self.queue.is_empty()
    }

    pub fn receive(&mut self) -> Check<Vec<(usize, Intent)>> {
        let mut ready = Vec::new();
        // Keep insertion order on ties. Different delays can invert two originals.
        while let Some(index) = self.queue.iter().position(|p| p.at <= self.now) {
            let packet = self.queue.remove(index);
            let socket = &mut self.sockets[packet.peer];
            if packet.generation != socket.generation {
                self.traffic.stale_socket += 1;
                continue;
            }
            let decoded = decode_world_client(&packet.bytes);
            if packet.bytes != encode_world_client(&packet.original)? {
                assert!(decoded.is_err(), "corrupt packet admitted");
                self.traffic.corrupt += 1;
                continue;
            }
            let frame = decoded?;
            assert_eq!(frame, packet.original);
            self.traffic.decoded += 1;
            // Mirror world_room/actions.rs. Consume before command validation.
            if frame.seq <= socket.high {
                if packet.copy {
                    self.traffic.replayed += 1;
                } else {
                    self.traffic.reordered += 1;
                }
                continue;
            }
            assert!(!packet.copy);
            assert!(socket.consumed.iter().all(|&seq| seq < frame.seq));
            socket.consumed.push(frame.seq);
            socket.high = frame.seq;
            ready.push((packet.peer, frame.intent));
        }
        self.now += 1;
        Ok(ready)
    }
}

#[test]
fn wire_boundaries() -> Check {
    let mut net = Network::new(1);
    let mut bytes = net.packet(0, Intent::CombatEndTurn, 0)?.bytes;
    assert!(decode_world_client(&bytes[..bytes.len() - 1]).is_err());
    bytes[0] = 0;
    assert_eq!(decode_world_client(&bytes), Err(WireError::Version(0)));
    bytes[0] = u8::try_from(WORLD_PROTOCOL_VERSION)?;
    bytes.push(0);
    assert_eq!(decode_world_client(&bytes), Err(WireError::TrailingBytes));
    bytes.resize(4097, 0);
    assert_eq!(decode_world_client(&bytes), Err(WireError::InvalidBattle));
    Ok(())
}
