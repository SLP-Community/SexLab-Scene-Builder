//! Animation decoding for the preview.
//!
//! Skyrim SE clips are `hkaSplineCompressedAnimation` (Havok 2010.2, little
//! endian). The `m_data` blob is cut into time blocks; each block holds, in
//! order:
//!
//! 1. one 4-byte mask per transform track: quantization (position 2 bits,
//!    rotation 4 bits, scale 2 bits) followed by one flag byte each for
//!    position, rotation and scale (low nibble: axis is constant, high
//!    nibble: axis is a spline), then one byte per float track, then padding
//!    to 4 bytes;
//! 2. per track the position, rotation and scale channels. A spline channel
//!    is `u16 items, u8 degree, u8 knots[items + degree + 2]`, then the
//!    control points (`items + 1` of them). Everything is 4-aligned at the end
//!    of a channel.
//!
//! Knots are measured in frames from the start of the block.
//! `hkaInterleavedUncompressedAnimation` (plain per-frame transforms) is also
//! accepted.
//!
//! - [`clip`] — `Clip`, the decoded animation you can sample.
//! - [`block`] — reading one time block.
//! - [`spline`] — B-spline evaluation and channel types.
//! - [`quat`] — rotation quantization formats.
//! - [`cursor`] — little-endian byte reads with alignment.

pub mod block;
pub mod clip;
pub mod cursor;
pub mod quat;
pub mod spline;
