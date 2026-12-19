use serde::{Deserialize, Serialize};

use super::NanoID;
use crate::encode_binary::EncodeBinary;

// Default spawn position for new nodes; matches the app's DEFAULT_NODE_ORIGIN_X/Y.
const DEFAULT_X: f32 = 40.0;
const DEFAULT_Y: f32 = 40.0;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Node {
    pub dest: Vec<NanoID>,
    pub x: f32,
    pub y: f32,
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.dest == other.dest
    }
}

impl Default for Node {
    fn default() -> Self {
        Self {
            dest: Default::default(),
            x: DEFAULT_X,
            y: DEFAULT_Y,
        }
    }
}

impl EncodeBinary for Node {
    fn get_byte_size(&self) -> usize {
        self.dest.get_byte_size()
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        self.dest.write_byte(buf);
    }
}
