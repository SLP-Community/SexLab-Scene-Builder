use serde::{Deserialize, Serialize};

use crate::encode_binary::EncodeBinary;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Sex {
    pub male: bool,
    pub female: bool,
    pub futa: bool,
}

impl Sex {
    /// Male-only sex (the `Default`).
    pub fn male() -> Self {
        Self {
            male: true,
            female: false,
            futa: false,
        }
    }

    /// Female-only sex.
    pub fn female() -> Self {
        Self {
            male: false,
            female: true,
            futa: false,
        }
    }

    /// Used for SLAL's literal `"type"` placeholder actor gender.
    pub fn all() -> Self {
        Self {
            male: true,
            female: true,
            futa: true,
        }
    }

    /// True when every gender is enabled (see [`Sex::all`]).
    pub fn is_all(&self) -> bool {
        self.male && self.female && self.futa
    }
}

impl EncodeBinary for Sex {
    fn get_byte_size(&self) -> usize {
        size_of::<u8>()
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        if !self.male && !self.female && !self.futa {
            panic!("Empty Sex definition");
        }
        buf.push(
            (1 << 0) * self.male as u8 + (1 << 1) * self.female as u8 + (1 << 2) * self.futa as u8,
        );
    }
}

impl Default for Sex {
    fn default() -> Self {
        Self {
            male: true,
            female: false,
            futa: false,
        }
    }
}
