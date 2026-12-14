//! `EncodeBinary` trait for `.slr` binary fields.

use std::collections::HashMap;

/// Fixed-point scale for `f32` fields (3 decimal places).
const FIXED_POINT_SCALE: f32 = 1000.0;

/// Fixed-point `i32` encoding for `f32` fields.
pub(crate) fn fixed_point_i32(value: f32) -> i32 {
    (value * FIXED_POINT_SCALE).round() as i32
}

pub trait EncodeBinary {
    fn get_byte_size(&self) -> usize;
    fn write_byte(&self, buf: &mut Vec<u8>);
}

impl EncodeBinary for String {
    fn get_byte_size(&self) -> usize {
        size_of::<u64>() + self.len() // u64 for length + string bytes
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        let len = self.len() as u64;
        buf.extend_from_slice(&len.to_be_bytes());
        buf.extend_from_slice(self.as_bytes());
    }
}

impl EncodeBinary for f32 {
    fn get_byte_size(&self) -> usize {
        size_of::<f32>()
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&fixed_point_i32(*self).to_be_bytes());
    }
}

impl EncodeBinary for bool {
    fn get_byte_size(&self) -> usize {
        size_of::<bool>()
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        buf.push(*self as u8);
    }
}

impl EncodeBinary for u8 {
    fn get_byte_size(&self) -> usize {
        size_of::<u8>()
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        buf.push(*self);
    }
}

impl EncodeBinary for u32 {
    fn get_byte_size(&self) -> usize {
        size_of::<u32>()
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.to_be_bytes());
    }
}

impl EncodeBinary for u64 {
    fn get_byte_size(&self) -> usize {
        size_of::<u64>()
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.to_be_bytes());
    }
}

impl<T: EncodeBinary> EncodeBinary for Vec<T> {
    fn get_byte_size(&self) -> usize {
        size_of::<u64>() + self.iter().map(|item| item.get_byte_size()).sum::<usize>()
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        let len = self.len() as u64;
        buf.extend_from_slice(&len.to_be_bytes());
        for item in self {
            item.write_byte(buf);
        }
    }
}

impl<K: EncodeBinary, V: EncodeBinary> EncodeBinary for HashMap<K, V> {
    fn get_byte_size(&self) -> usize {
        size_of::<u64>()
            + self
                .iter()
                .map(|(key, value)| key.get_byte_size() + value.get_byte_size())
                .sum::<usize>()
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        let len = self.len() as u64;
        buf.extend_from_slice(&len.to_be_bytes());
        for (key, value) in self {
            key.write_byte(buf);
            value.write_byte(buf);
        }
    }
}
