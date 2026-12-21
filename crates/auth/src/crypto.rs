//! Server crypto adapters. Preserve the canonical v1/v2 token and password bytes.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::{
    digest, hmac, pbkdf2,
    rand::{SecureRandom, SystemRandom},
};
use std::num::NonZeroU32;
use subtle::ConstantTimeEq;

const PASSWORD_ITERATIONS: u32 = 100_000;

/// Request fresh operating-system entropy. A failed request has no fallback.
pub fn random_bytes<const N: usize>() -> Option<[u8; N]> {
    let mut bytes = [0; N];
    SystemRandom::new().fill(&mut bytes).ok()?;
    Some(bytes)
}

/// SHA-256 digest in the fixed record format.
#[must_use]
pub fn sha256(message: &[u8]) -> [u8; 32] {
    let mut bytes = [0; 32];
    bytes.copy_from_slice(digest::digest(&digest::SHA256, message).as_ref());
    bytes
}

/// Compute the full RFC 2104 authentication tag.
#[must_use]
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let key = hmac::Key::new(hmac::HMAC_SHA256, key);
    let mut bytes = [0; 32];
    bytes.copy_from_slice(hmac::sign(&key, message).as_ref());
    bytes
}

/// Derive one 32-byte PBKDF2 block. The iteration count must be positive.
#[must_use]
pub fn pbkdf2_hmac_sha256(password: &[u8], salt: &[u8], iterations: u32) -> [u8; 32] {
    let Some(rounds) = NonZeroU32::new(iterations) else {
        panic!("PBKDF2 requires at least one iteration");
    };
    let mut key = [0; 32];
    pbkdf2::derive(pbkdf2::PBKDF2_HMAC_SHA256, rounds, salt, password, &mut key);
    key
}

/// Stores the work factor, a fresh OS-generated salt and the derived key.
#[must_use]
pub fn hash_password(password: &str, salt: [u8; 16]) -> String {
    let key = pbkdf2_hmac_sha256(password.as_bytes(), &salt, PASSWORD_ITERATIONS);
    format!(
        "pbkdf2${PASSWORD_ITERATIONS}${}${}",
        base64url_encode(&salt),
        base64url_encode(&key)
    )
}

/// Accepts only canonical hashes with the supported work factor. A corrupt
/// record cannot select an unbounded iteration count or a shorter comparison.
#[must_use]
pub fn verify_password(password: &str, encoded: &str) -> bool {
    let mut fields = encoded.split('$');
    let (Some("pbkdf2"), Some(rounds), Some(salt), Some(key), None) = (
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
    ) else {
        return false;
    };
    if rounds != PASSWORD_ITERATIONS.to_string() || salt.len() != 22 || key.len() != 43 {
        return false;
    }
    let (Some(salt), Some(key)) = (base64url_decode(salt), base64url_decode(key)) else {
        return false;
    };
    NonZeroU32::new(PASSWORD_ITERATIONS).is_some_and(|rounds| {
        pbkdf2::verify(
            pbkdf2::PBKDF2_HMAC_SHA256,
            rounds,
            &salt,
            password.as_bytes(),
            &key,
        )
        .is_ok()
    })
}

/// Compare all bytes for equal public lengths.
#[must_use]
pub fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    bool::from(left.ct_eq(right))
}

/// Verify all 32 bytes of an HMAC tag.
#[must_use]
pub fn verify_hmac_sha256(key: &[u8], message: &[u8], tag: &[u8]) -> bool {
    hmac::verify(&hmac::Key::new(hmac::HMAC_SHA256, key), message, tag).is_ok()
}

/// Encode using the URL-safe alphabet of RFC 4648 section 5 without padding.
#[must_use]
pub fn base64url_encode(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Reject padding, stray characters, incomplete octets and nonzero unused bits.
#[must_use]
pub fn base64url_decode(encoded: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(encoded).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;

    fn hex(bytes: &[u8]) -> String {
        let mut output = String::new();
        for byte in bytes {
            let _ = write!(output, "{byte:02x}");
        }
        output
    }

    #[test]
    #[should_panic(expected = "PBKDF2 requires at least one iteration")]
    fn pbkdf2_rejects_zero_cost() {
        let _ = pbkdf2_hmac_sha256(b"password", b"salt", 0);
    }

    #[test]
    fn rfc6070_inputs_with_hmac_sha256() {
        // RFC 6070 uses SHA-1. These 32-byte answers use the same inputs with SHA-256.
        for (rounds, expected) in [
            (
                1,
                "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b",
            ),
            (
                2,
                "ae4d0c95af6b46d32d0adff928f06dd02a303f8ef3c251dfd6e2d85a95474c43",
            ),
            (
                4096,
                "c5e478d59288c841aa530db6845c4c8d962893a001ce4e11a4963873aa98134a",
            ),
        ] {
            assert_eq!(
                hex(&pbkdf2_hmac_sha256(b"password", b"salt", rounds)),
                expected
            );
        }
        assert_eq!(
            hex(&pbkdf2_hmac_sha256(b"pass\0word", b"sa\0lt", 4096)),
            "89b69d0516f829893c696226650a86878c029ac13ee276509d5ae58b6466a724"
        );
    }

    #[test]
    fn password_encoding_rejects_wrong_password_and_malformed_records() {
        let hash = hash_password(
            "password",
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        );
        assert_eq!(
            hash,
            "pbkdf2$100000$AAECAwQFBgcICQoLDA0ODw$op_qD-2FxbhhDC5Wl-pBtVhxOeWKOI4Me3ztMNTm2N8"
        );
        assert!(verify_password("password", &hash));
        assert!(!verify_password("Password", &hash));
        for record in [
            String::new(),
            hash.replace("pbkdf2", "sha256"),
            hash.replace("100000", "0"),
            hash.replace("100000", "4294967295"),
            hash.replace("AAECAw", "AA"),
            hash.replace("AA", "!!"),
            hash[..hash.len() - 1].to_owned(),
            format!("{hash}$"),
        ] {
            assert!(!verify_password("password", &record));
        }
    }

    #[test]
    fn nist_sha256_one_and_two_block_examples() {
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(&sha256(
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
            )),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn sha256_empty_and_million_a() {
        assert_eq!(
            hex(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(&sha256(&vec![b'a'; 1_000_000])),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn rfc4231_hmac_sha256_cases_1_2_and_6() {
        assert_eq!(
            hex(&hmac_sha256(&[0x0b; 20], b"Hi There")),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
        assert_eq!(
            hex(&hmac_sha256(b"Jefe", b"what do ya want for nothing?")),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        assert_eq!(
            hex(&hmac_sha256(
                &[0xaa; 131],
                b"Test Using Larger Than Block-Size Key - Hash Key First"
            )),
            "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
        );
    }

    #[test]
    fn verifies_the_entire_tag() {
        let tag = hmac_sha256(b"key", b"message");
        assert!(verify_hmac_sha256(b"key", b"message", &tag));
        assert!(!verify_hmac_sha256(b"key", b"message", &tag[..31]));
        for i in 0..tag.len() {
            let mut changed = tag;
            changed[i] ^= 1;
            assert!(!verify_hmac_sha256(b"key", b"message", &changed));
        }
    }

    #[test]
    fn base64url_round_trips_all_byte_values_and_lengths() {
        let bytes: Vec<u8> = (0..=255).collect();
        for len in 0..=bytes.len() {
            let data = &bytes[..len];
            assert_eq!(
                base64url_decode(&base64url_encode(data)).as_deref(),
                Some(data)
            );
        }
        assert_eq!(base64url_encode(&[0xfb, 0xff]), "-_8");
        assert_eq!(base64url_encode(b"f"), "Zg");
        assert_eq!(base64url_encode(b"foo"), "Zm9v");
    }

    #[test]
    fn base64url_rejects_noncanonical_encodings() {
        for invalid in ["a", "Zg==", "Zh", "Zm9", "+/8", "Zm 9v", "é"] {
            assert!(base64url_decode(invalid).is_none(), "{invalid}");
        }
    }
}
