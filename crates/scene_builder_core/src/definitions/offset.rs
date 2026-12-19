use std::mem::size_of;

use serde::{Deserialize, Serialize};

use crate::encode_binary::{EncodeBinary, fixed_point_i32};

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
pub struct Offset {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub r: f32,
}

impl EncodeBinary for Offset {
    fn get_byte_size(&self) -> usize {
        size_of::<Offset>()
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        for value in [self.x, self.y, self.z, self.r] {
            buf.extend_from_slice(&fixed_point_i32(value).to_be_bytes());
        }
    }
}
