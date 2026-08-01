//! Integration tests for the varint codec.
//!
//! The path attribute keeps the tests independent of the package name, which
//! may contain hyphens.

#[path = "../src/codec.rs"]
mod codec;

use std::io::Cursor;

use codec::{decode, decode_slice, encode, encode_into, DecodeError, MAX_BYTES};

#[test]
fn encodes_small_values() {
    assert_eq!(encode(0), vec![0x00]);
    assert_eq!(encode(1), vec![0x01]);
    assert_eq!(encode(127), vec![0x7f]);
}

#[test]
fn encodes_multi_byte_values() {
    assert_eq!(encode(128), vec![0x80, 0x01]);
    assert_eq!(encode(300), vec![0xac, 0x02]);
    assert_eq!(encode(16_383), vec![0xff, 0x7f]);
}

#[test]
fn round_trips_boundary_values() {
    for value in [0, 1, 127, 128, 300, 65_535, 1 << 32, u64::MAX] {
        let bytes = encode(value);
        let (decoded, used) = decode_slice(&bytes).expect("decode");
        assert_eq!(decoded, value);
        assert_eq!(used, bytes.len());
    }
}

#[test]
fn decode_reports_truncated_input() {
    let mut reader = Cursor::new(vec![0x80]);
    assert!(matches!(decode(&mut reader), Err(DecodeError::UnexpectedEof)));
}

#[test]
fn decode_rejects_overlong_varint() {
    let mut reader = Cursor::new(vec![0x80; MAX_BYTES + 1]);
    assert!(matches!(decode(&mut reader), Err(DecodeError::TooLong)));
}

#[test]
fn decode_rejects_overflow() {
    let mut bytes = vec![0x80; 9];
    bytes.push(0x02);
    let mut reader = Cursor::new(bytes);
    assert!(matches!(decode(&mut reader), Err(DecodeError::Overflow)));
}

#[test]
fn decode_leaves_trailing_bytes() {
    let mut reader = Cursor::new(vec![0xac, 0x02, 0xff]);
    assert_eq!(decode(&mut reader).expect("decode"), 300);
    assert_eq!(reader.position(), 2);
}

#[test]
fn encode_into_counts_bytes() {
    let mut buffer = Vec::new();
    let written = encode_into(300, &mut buffer).expect("write");
    assert_eq!(written, 2);
    assert_eq!(buffer, vec![0xac, 0x02]);
}
