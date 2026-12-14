use serde::{Deserialize, Serialize};

use super::Offset;
use crate::encode_binary::EncodeBinary;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct FurnitureData {
    pub furni_types: Vec<String>,
    pub allow_bed: bool,
    pub offset: Offset,
}

impl Default for FurnitureData {
    fn default() -> Self {
        Self {
            furni_types: vec!["None".into()],
            allow_bed: Default::default(),
            offset: Default::default(),
        }
    }
}

impl EncodeBinary for FurnitureData {
    fn get_byte_size(&self) -> usize {
        self.furni_types.get_byte_size()
            + self.allow_bed.get_byte_size()
            + self.offset.get_byte_size()
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        let furni_bytes = super::furniture_flags::as_furniture(&self.furni_types);
        buf.extend_from_slice(&furni_bytes.bits().to_be_bytes());
        self.allow_bed.write_byte(buf);
        self.offset.write_byte(buf);
    }
}
