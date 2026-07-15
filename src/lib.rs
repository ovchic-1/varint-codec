//! Small unsigned varint codec with streaming decode support.
//!
//! The codec lives in [`codec`] so the command line front end and any future
//! library consumer share one implementation.

pub mod codec;

pub use codec::{decode, decode_slice, encode, encode_into, DecodeError};
