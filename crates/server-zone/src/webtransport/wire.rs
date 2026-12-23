//! Length-prefixed application records on a single ordered bi-stream.
use crate::{auth_http::Auth, delta::MAX_BYTES, world_room::Mailbox};
use std::sync::Arc;
use wtransport::{RecvStream, SendStream};

pub(super) type Result<T> = std::result::Result<T, ()>;
pub(super) const AUTH: u8 = 0;
pub(super) const WORLD: u8 = 1;
pub(crate) const CHAT: u8 = 2;
pub(crate) const CRAFT: u8 = 3;
pub(crate) const QUEST: u8 = 4;
pub(crate) const HISTORY: u8 = 5;
pub(super) const ACK: u8 = 0xd2;
pub(super) const STEER: u8 = 0xd3;

pub(super) async fn read(input: &mut RecvStream) -> Result<Vec<u8>> {
    let mut prefix = [0; 2];
    input.read_exact(&mut prefix).await.map_err(|_| ())?;
    let len = usize::from(u16::from_le_bytes(prefix));
    if !(1..=4096).contains(&len) {
        return Err(());
    }
    let mut data = vec![0; len];
    input.read_exact(&mut data).await.map_err(|_| ())?;
    Ok(data)
}

/// Replace `record` with the length prefix and payload. One logical record is
/// one write, so the driver can never flush a packet holding a lone prefix.
fn frame(record: &mut Vec<u8>, data: &[u8]) -> Result<()> {
    if !(1..=4096).contains(&data.len()) {
        return Err(());
    }
    let prefix = u16::try_from(data.len()).map_err(|_| ())?;
    record.clear();
    record.extend(prefix.to_le_bytes());
    record.extend_from_slice(data);
    Ok(())
}

pub(super) async fn write(out: &mut SendStream, record: &mut Vec<u8>, data: &[u8]) -> Result<()> {
    frame(record, data)?;
    tokio::time::timeout(crate::delivery::STALL, out.write_all(record))
        .await
        .map_err(|_| ())?
        .map_err(|_| ())
}

pub(super) fn hello(bytes: &[u8]) -> Result<&str> {
    let [AUTH, v0, v1, d0, d1, token @ ..] = bytes else {
        return Err(());
    };
    if u16::from_le_bytes([*v0, *v1]) != proto::WORLD_PROTOCOL_VERSION
        || usize::from(u16::from_le_bytes([*d0, *d1])) < MAX_BYTES
        || token.is_empty()
        || token.len() > 2048
        || !token.iter().all(u8::is_ascii_graphic)
    {
        return Err(());
    }
    std::str::from_utf8(token).map_err(|_| ())
}

pub(super) async fn rpc(
    auth: &Arc<Auth>,
    room: &Mailbox,
    token: &str,
    tag: u8,
    body: &[u8],
) -> Result<Vec<Vec<u8>>> {
    let (status, response) =
        crate::auth_http::ordered::dispatch(auth, room, token, tag, body).await?;
    if response.len() > 32 * 1024 {
        return Err(());
    }
    let mut frames = Vec::new();
    let count = u8::try_from(response.len().div_ceil(4091)).map_err(|_| ())?;
    for (index, data) in (0..count).zip(response.chunks(4091)) {
        let [lo, hi] = status.to_le_bytes();
        let mut frame = vec![tag | 128, index, count, lo, hi];
        frame.extend(data);
        frames.push(frame);
    }
    Ok(frames)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_is_one_contiguous_buffer_and_reuses_its_allocation() {
        let mut record = Vec::new();
        assert_eq!(frame(&mut record, &[7; 4096]), Ok(()));
        assert_eq!(record[..3], [0, 16, 7]);
        assert_eq!(record.len(), 4098);
        let buffer = record.as_ptr();
        assert_eq!(frame(&mut record, &[9]), Ok(()));
        assert_eq!(record, [1, 0, 9]);
        assert_eq!(record.as_ptr(), buffer);
        for len in [0, 4097] {
            assert_eq!(frame(&mut record, &vec![0; len]), Err(()));
        }
    }

    #[test]
    fn handshake_requires_version_unreliable_support_and_one_bearer() {
        let mut msg = vec![0, 16, 0, 228, 2, b'X'];
        assert_eq!(hello(&msg), Ok("X"));
        for len in 0..6 {
            assert!(hello(&msg[..len]).is_err());
        }
        for (i, v) in [(0, 2), (1, 15), (2, 1), (3, 227), (5, b' '), (5, 0xff)] {
            let mut bad = msg.clone();
            bad[i] = v;
            assert!(hello(&bad).is_err());
        }
        msg.extend([1; 4096]);
        assert!(hello(&msg).is_err());
    }
}
