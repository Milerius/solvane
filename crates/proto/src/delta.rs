//! Slot bindings change on interest entry or appearance updates. Motion frames
//! reference those slots within an epoch and never carry static character data.

use kernel::CharId;
use serde::{Deserialize, Serialize};
use sim_core::{ORIGIN_X_MM, ORIGIN_Z_MM, WorldPeerState};

const MOTION_TAG: u8 = 1;
const IDENTITY_TAG: u8 = 2;
const HEADER_BYTES: usize = 16;
const RECORD_BYTES: usize = 6;
const TURN_MRAD: i32 = 6283;

/// A viewer-local slot binding. Send once on entry, then only on change.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PeerIdentity {
    /// Index in the viewer's interest set.
    pub slot: u8,
    /// Persistent character ID.
    pub char_id: CharId,
    /// Display name.
    pub name: String,
    /// Catalog appearance in kernel byte order.
    pub appearance: [u8; 12],
}

/// Encode an epoch's entering or changed identities as one tagged message.
pub fn encode_peer_identities(
    epoch: u16,
    peers: &[PeerIdentity],
) -> Result<Vec<u8>, crate::WireError> {
    postcard::to_allocvec(&(IDENTITY_TAG, epoch, peers)).map_err(crate::WireError::Codec)
}

/// Decode one identity batch, rejecting foreign tags and trailing bytes.
pub fn decode_peer_identities(bytes: &[u8]) -> Result<(u16, Vec<PeerIdentity>), crate::WireError> {
    let (tag, epoch, peers): (u8, _, _) = crate::decode(bytes)?;
    if tag != IDENTITY_TAG {
        return Err(crate::WireError::Version(u16::from(tag)));
    }
    Ok((epoch, peers))
}

/// A pose independent of the name and appearance. Wire order is explicit in
/// [`Self::to_bytes`], independent of the host's alignment and endianness.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct PeerMotionRecord {
    /// Viewer-local slot.
    pub slot: u8,
    /// Heading in the top six bits, then moving and aboard-skiff flags.
    pub yaw_gait: u8,
    /// X offset from −14 m in 1/64 m steps.
    pub x_q: u16,
    /// Z offset from −31 m in 1/64 m steps.
    pub z_q: u16,
}

fn quantize(mm: i32, origin: i32) -> u16 {
    let offset = (i64::from(mm) - i64::from(origin)).max(0);
    u16::try_from((offset * 64 + 500) / 1000).unwrap_or(u16::MAX)
}

impl PeerMotionRecord {
    /// Quantize a grounded pose, rounding to nearest and clamping out-of-domain coordinates.
    pub fn from_peer(slot: u8, peer: &WorldPeerState) -> Self {
        let angle = i32::from(peer.yaw_mrad).rem_euclid(TURN_MRAD);
        let yaw = ((angle * 64 + TURN_MRAD / 2) / TURN_MRAD) % 64;
        let gait = (u8::from(peer.moving) << 1) | u8::from(peer.aboard_skiff);
        Self {
            slot,
            x_q: quantize(peer.pos.x_mm, ORIGIN_X_MM),
            z_q: quantize(peer.pos.z_mm, ORIGIN_Z_MM),
            yaw_gait: (u8::try_from(yaw).unwrap_or_default() << 2) | gait,
        }
    }

    /// Reconstruct horizontal position to the nearest millimeter.
    pub fn xz_mm(&self) -> (i32, i32) {
        let mm = |q| (i32::from(q) * 1000 + 32) / 64;
        (ORIGIN_X_MM + mm(self.x_q), ORIGIN_Z_MM + mm(self.z_q))
    }

    /// Signed heading in milliradians from +Z toward +X.
    pub fn yaw_mrad(&self) -> i16 {
        let heading = i32::from(self.yaw_gait >> 2);
        let signed = if heading >= 32 { heading - 64 } else { heading };
        i16::try_from((signed * TURN_MRAD + signed.signum() * 32) / 64).unwrap_or_default()
    }

    /// Whether locomotion is active.
    pub fn moving(&self) -> bool {
        self.yaw_gait & 2 != 0
    }

    /// Whether the peer rides the skiff.
    pub fn aboard_skiff(&self) -> bool {
        self.yaw_gait & 1 != 0
    }

    /// Encode slot, little-endian X and Z, and packed heading and gait.
    pub const fn to_bytes(&self) -> [u8; RECORD_BYTES] {
        let [x0, x1] = self.x_q.to_le_bytes();
        let [z0, z1] = self.z_q.to_le_bytes();
        [self.slot, x0, x1, z0, z1, self.yaw_gait]
    }

    /// Every six-byte sequence represents one pose.
    pub const fn from_bytes([slot, x0, x1, z0, z1, yaw_gait]: [u8; RECORD_BYTES]) -> Self {
        Self {
            slot,
            x_q: u16::from_le_bytes([x0, x1]),
            z_q: u16::from_le_bytes([z0, z1]),
            yaw_gait,
        }
    }
}

/// One movement update with a 16-byte header. An empty update still acknowledges input.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeltaTickFrame {
    /// Generation of the viewer's slot bindings.
    pub epoch: u16,
    /// Authoritative simulation tick.
    pub tick: u32,
    /// Latest processed input sequence for this viewer.
    pub last_seq: u64,
    /// Only changed poses due for this viewer.
    pub records: Vec<PeerMotionRecord>,
}

/// Errors in the fixed-size movement format.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeltaError {
    /// More records than the one-byte count permits.
    TooManyRecords,
    /// Not a movement frame.
    WrongTag,
    /// Incomplete header, truncated records or trailing bytes.
    InvalidLength,
}

impl std::fmt::Display for DeltaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TooManyRecords => "delta record count exceeds 255",
            Self::WrongTag => "invalid delta tag",
            Self::InvalidLength => "invalid delta frame length",
        })
    }
}

impl std::error::Error for DeltaError {}

/// Encode a tagged header and a bounded number of fixed-width records.
pub fn encode_delta_frame(frame: &DeltaTickFrame) -> Result<Vec<u8>, DeltaError> {
    let count = u8::try_from(frame.records.len()).map_err(|_| DeltaError::TooManyRecords)?;
    let mut bytes = Vec::with_capacity(HEADER_BYTES + RECORD_BYTES * frame.records.len());
    bytes.push(MOTION_TAG);
    bytes.extend(frame.epoch.to_le_bytes());
    bytes.extend(frame.tick.to_le_bytes());
    bytes.extend(frame.last_seq.to_le_bytes());
    bytes.push(count);
    for record in &frame.records {
        bytes.extend(record.to_bytes());
    }
    Ok(bytes)
}

/// Decode exactly one movement message. Validate the entire length before allocating.
pub fn decode_delta_frame(bytes: &[u8]) -> Result<DeltaTickFrame, DeltaError> {
    let (header, body) = bytes
        .split_first_chunk::<HEADER_BYTES>()
        .ok_or(DeltaError::InvalidLength)?;
    if header[0] != MOTION_TAG {
        return Err(DeltaError::WrongTag);
    }
    if body.len() != usize::from(header[15]) * RECORD_BYTES {
        return Err(DeltaError::InvalidLength);
    }
    let (chunks, _) = body.as_chunks::<RECORD_BYTES>();
    Ok(DeltaTickFrame {
        epoch: u16::from_le_bytes([header[1], header[2]]),
        tick: u32::from_le_bytes(
            header[3..7]
                .try_into()
                .map_err(|_| DeltaError::InvalidLength)?,
        ),
        last_seq: u64::from_le_bytes(
            header[7..15]
                .try_into()
                .map_err(|_| DeltaError::InvalidLength)?,
        ),
        records: chunks
            .iter()
            .copied()
            .map(PeerMotionRecord::from_bytes)
            .collect(),
    })
}

/// Compare due peers to their last **sent** poses in this epoch, by slot.
/// Preserve current order and include the first stopped pose, turns and boarding changes.
pub fn diff_moving_peers(
    prev: &[PeerMotionRecord],
    curr: &[PeerMotionRecord],
) -> Vec<PeerMotionRecord> {
    let mut slots = [None; 256];
    for peer in prev {
        slots[usize::from(peer.slot)] = Some(peer);
    }
    curr.iter()
        .filter(|peer| slots[usize::from(peer.slot)] != Some(*peer))
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::ClassId;
    use sim_core::{add_free_player, spawn_valdoria_world};

    fn peer() -> WorldPeerState {
        add_free_player(
            &mut spawn_valdoria_world(),
            CharId(1),
            "Pearl".into(),
            ClassId::RIFTWEAVER,
        )
    }

    #[test]
    fn identity_is_separate_and_epoch_bound() -> Result<(), crate::WireError> {
        let identity = PeerIdentity {
            slot: 2,
            char_id: CharId(900),
            name: "風".into(),
            appearance: [1; 12],
        };
        let mut bytes = encode_peer_identities(300, std::slice::from_ref(&identity))?;
        assert_eq!(decode_peer_identities(&bytes)?, (300, vec![identity]));
        assert!(decode_delta_frame(&bytes).is_err());
        bytes.push(0);
        assert_eq!(
            decode_peer_identities(&bytes),
            Err(crate::WireError::TrailingBytes)
        );
        Ok(())
    }

    #[test]
    fn record_is_six_bytes_in_wire_order() {
        let record = PeerMotionRecord {
            slot: 7,
            x_q: 0x1234,
            z_q: 0x5678,
            yaw_gait: 0xab,
        };
        assert_eq!(size_of::<PeerMotionRecord>(), 6);
        assert_eq!(record.to_bytes(), [7, 0x34, 0x12, 0x78, 0x56, 0xab]);
        assert_eq!(PeerMotionRecord::from_bytes(record.to_bytes()), record);
    }

    #[test]
    fn continent_round_trip_at_every_millimeter_on_each_axis() {
        let mut state = peer();
        // The axes are independent. Bound both errors to 8 mm, so even the
        // diagonal worst case is less than one 15.625 mm quantization step.
        let (w, d) = (sim_core::GRID_WIDTH, sim_core::GRID_DEPTH);
        let span = |cells: u16| i32::from(cells) * sim_core::CELL_SIZE_MM;
        for offset in 0..=span(w.max(d)) {
            state.pos.x_mm = ORIGIN_X_MM + offset.min(span(w));
            state.pos.z_mm = ORIGIN_Z_MM + offset.min(span(d));
            let record = PeerMotionRecord::from_peer(0, &state);
            let (x, z) = PeerMotionRecord::from_bytes(record.to_bytes()).xz_mm();
            assert!(x.abs_diff(state.pos.x_mm) <= 8 && z.abs_diff(state.pos.z_mm) <= 8);
            if offset == 0 {
                assert_eq!((record.x_q, record.z_q), (0, 0));
            }
        }
        let edge = PeerMotionRecord::from_peer(0, &state);
        // One quantum is a 64th of a meter, so half a cell is 32.
        assert_eq!((edge.x_q, edge.z_q), (w * 32, d * 32));
    }

    #[test]
    fn heading_wrap_and_gait_bits_are_independent() {
        let mut state = peer();
        for yaw in -3142..=3142 {
            state.yaw_mrad = yaw;
            for flags in 0..4 {
                state.moving = flags & 2 != 0;
                state.aboard_skiff = flags & 1 != 0;
                let record = PeerMotionRecord::from_peer(3, &state);
                assert_eq!(record.moving(), state.moving);
                assert_eq!(record.aboard_skiff(), state.aboard_skiff);
                let error = i32::from(record.yaw_mrad().abs_diff(yaw));
                assert!(error.min(TURN_MRAD - error) <= 50);
            }
        }
    }

    fn frame(count: u8) -> DeltaTickFrame {
        DeltaTickFrame {
            epoch: 0x0201,
            tick: 0x0605_0403,
            last_seq: 0x0e0d_0c0b_0a09_0807,
            records: (0..count)
                .map(|slot| PeerMotionRecord::from_bytes([slot; 6]))
                .collect(),
        }
    }

    #[test]
    fn exact_header_and_lengths_for_every_legal_count() -> Result<(), DeltaError> {
        for count in 0..=255 {
            let frame = frame(count);
            let bytes = encode_delta_frame(&frame)?;
            assert_eq!(bytes.len(), 16 + 6 * usize::from(count));
            assert_eq!(
                &bytes[..16],
                &[1, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, count]
            );
            assert_eq!(decode_delta_frame(&bytes)?, frame);
        }
        Ok(())
    }

    #[test]
    fn reject_invalid_tag_count_truncation_and_suffixes() -> Result<(), DeltaError> {
        let mut oversized = frame(255);
        oversized
            .records
            .push(PeerMotionRecord::from_bytes([255; 6]));
        assert_eq!(
            encode_delta_frame(&oversized),
            Err(DeltaError::TooManyRecords)
        );
        let mut bytes = encode_delta_frame(&frame(3))?;
        for end in 0..bytes.len() {
            assert_eq!(
                decode_delta_frame(&bytes[..end]),
                Err(DeltaError::InvalidLength)
            );
        }
        bytes[15] = 2;
        assert_eq!(decode_delta_frame(&bytes), Err(DeltaError::InvalidLength));
        bytes[15] = 3;
        bytes.push(0);
        assert_eq!(decode_delta_frame(&bytes), Err(DeltaError::InvalidLength));
        bytes.pop();
        bytes[0] = 0xff;
        assert_eq!(decode_delta_frame(&bytes), Err(DeltaError::WrongTag));
        Ok(())
    }

    #[test]
    fn silence_is_by_slot_and_preserves_a_stop() {
        let idle = PeerMotionRecord::from_bytes([0; 6]);
        let walking = PeerMotionRecord {
            slot: 1,
            yaw_gait: 2,
            ..idle
        };
        let stop = PeerMotionRecord {
            yaw_gait: 0,
            ..walking
        };
        let board = PeerMotionRecord {
            yaw_gait: 1,
            ..idle
        };
        assert_eq!(diff_moving_peers(&[], &[idle]), [idle]);
        assert_eq!(diff_moving_peers(&[idle, walking], &[stop, idle]), [stop]);
        assert_eq!(diff_moving_peers(&[stop, idle], &[idle, stop]), []);
        assert_eq!(diff_moving_peers(&[stop, idle], &[board]), [board]);
    }
}
