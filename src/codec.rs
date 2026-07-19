//! Unsigned varint encoding and decoding for byte streams.
//!
//! Each byte carries seven payload bits, least significant group first, and the
//! high bit marks continuation. A `u64` therefore needs at most ten bytes.

use std::fmt;
use std::io::{self, Read, Write};

/// Payload bits carried by one varint byte.
pub const GROUP_BITS: u32 = 7;

/// Maximum number of bytes a `u64` varint can occupy.
pub const MAX_BYTES: usize = 10;

/// Errors returned while decoding a varint.
#[derive(Debug)]
pub enum DecodeError {
    /// The reader ended before a byte without the continuation bit.
    UnexpectedEof,
    /// The stream kept the continuation bit set past ten bytes.
    TooLong,
    /// The final byte carries payload bits that do not fit in a `u64`.
    Overflow,
    /// The underlying reader failed.
    Io(io::Error),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::UnexpectedEof => write!(f, "stream ended inside a varint"),
            DecodeError::TooLong => write!(f, "varint is longer than {MAX_BYTES} bytes"),
            DecodeError::Overflow => write!(f, "varint does not fit in a u64"),
            DecodeError::Io(err) => write!(f, "read failed: {err}"),
        }
    }
}

impl std::error::Error for DecodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DecodeError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for DecodeError {
    fn from(err: io::Error) -> Self {
        if err.kind() == io::ErrorKind::UnexpectedEof {
            DecodeError::UnexpectedEof
        } else {
            DecodeError::Io(err)
        }
    }
}

/// Encode `value` into a fresh byte vector.
pub fn encode(value: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(MAX_BYTES);
    encode_into(value, &mut out).expect("writing to a Vec cannot fail");
    out
}

/// Encode `value` into `out`, returning the number of bytes written.
pub fn encode_into<W: Write>(mut value: u64, out: &mut W) -> io::Result<usize> {
    let mut written = 0;
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= GROUP_BITS;
        if value != 0 {
            byte |= 0x80;
        }
        out.write_all(&[byte])?;
        written += 1;
        if value == 0 {
            return Ok(written);
        }
    }
}

/// Read one varint from `reader`, consuming exactly the bytes it needs.
pub fn decode<R: Read>(reader: &mut R) -> Result<u64, DecodeError> {
    let mut value: u64 = 0;
    let mut shift: u32 = 0;
    let mut buf = [0u8; 1];
    for _ in 0..MAX_BYTES {
        reader.read_exact(&mut buf)?;
        let byte = buf[0];
        let payload = u64::from(byte & 0x7f);
        if shift == 63 && payload > 1 {
            return Err(DecodeError::Overflow);
        }
        value |= payload << shift;
        if byte & 0x80 == 0 {
            return Ok(value);
        }
        shift += GROUP_BITS;
    }
    Err(DecodeError::TooLong)
}

/// Decode from a slice, returning the value and the number of bytes consumed.
pub fn decode_slice(bytes: &[u8]) -> Result<(u64, usize), DecodeError> {
    let mut cursor = io::Cursor::new(bytes);
    let value = decode(&mut cursor)?;
    Ok((value, cursor.position() as usize))
}
