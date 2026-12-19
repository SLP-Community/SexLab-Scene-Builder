use serde::{Deserialize, Serialize};

use crate::encode_binary::EncodeBinary;

#[derive(Default, Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NanoID(pub String);

impl NanoID {
    const NANOID_ALPHABET: [char; 36] = [
        'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r',
        's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
    ];
    const PREFIX_HASH_LEN: usize = 4;
    const NANOID_LENGTH: usize = 8;

    fn assert_valid_len(len: usize) {
        assert!(
            len == Self::NANOID_LENGTH || len == Self::PREFIX_HASH_LEN,
            "NanoID length must be either {} or {}",
            Self::NANOID_LENGTH,
            Self::PREFIX_HASH_LEN
        );
    }

    pub fn new_prefix() -> Self {
        Self::new(Self::PREFIX_HASH_LEN)
    }

    pub fn new_nanoid() -> Self {
        Self::new(Self::NANOID_LENGTH)
    }

    fn new(len: usize) -> Self {
        Self::assert_valid_len(len);
        NanoID(nanoid::nanoid!(len, &Self::NANOID_ALPHABET))
    }
}

impl EncodeBinary for NanoID {
    fn get_byte_size(&self) -> usize {
        Self::assert_valid_len(self.0.len());
        self.0.len()
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(self.0.as_bytes());
    }
}
