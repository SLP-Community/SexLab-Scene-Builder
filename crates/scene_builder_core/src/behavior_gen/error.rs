//! Error types for the behavior generator and its HKX conversion.

use std::{fmt, io};

#[derive(Debug)]
pub struct AnimlistParseError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for AnimlistParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AnimList line {}: {}", self.line, self.message)
    }
}

/// Why packing Havok XML into HKX bytes failed.
#[derive(Debug)]
pub enum HkxPackError {
    /// The XML is malformed or has a dangling pointer.
    Parse(String),
    /// The class graph has a dependency cycle, a dangling pointer, an object
    /// not reachable from `hkRootLevelContainer`, or no `hkRootLevelContainer`.
    GraphInvalid(String),
    /// Writing the HKX bytes failed.
    Serialize(String),
    /// Reading an HKX file back into XML failed.
    Unpack(String),
}

impl std::fmt::Display for HkxPackError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse(s) => write!(f, "HKX pack failed: parse xml: {s}"),
            Self::GraphInvalid(s) => write!(f, "HKX pack failed: graph invalid: {s}"),
            Self::Serialize(s) => write!(f, "HKX pack failed: serialize: {s}"),
            Self::Unpack(s) => write!(f, "HKX unpack failed: {s}"),
        }
    }
}

impl std::error::Error for HkxPackError {}

/// Failure converting a file: reading/writing it, or the conversion itself.
#[derive(Debug)]
pub enum HkxFileError {
    Io(io::Error),
    Pack(HkxPackError),
}

impl std::fmt::Display for HkxFileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "{e}"),
            Self::Pack(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for HkxFileError {}

impl From<io::Error> for HkxFileError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<HkxPackError> for HkxFileError {
    fn from(e: HkxPackError) -> Self {
        Self::Pack(e)
    }
}

#[derive(Debug)]
pub enum BehaviorGenError {
    Io(io::Error),
    Parse(AnimlistParseError),
    Pack(HkxPackError),
    /// Expected skip (unsupported AnimList types, canine alias lists already filtered by path).
    Skipped(String),
    /// AnimList is not under `meshes/actors/.../animations/<pack>/`.
    InvalidLayout(String),
    EmptyList,
    /// One or more hard failures while walking a tree.
    Failed(String),
}

impl std::fmt::Display for BehaviorGenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "{e}"),
            Self::Parse(e) => write!(f, "{e}"),
            Self::Pack(e) => write!(f, "{e}"),
            Self::Skipped(s) | Self::InvalidLayout(s) | Self::Failed(s) => write!(f, "{s}"),
            Self::EmptyList => write!(f, "AnimList has no animation lines"),
        }
    }
}

impl From<io::Error> for BehaviorGenError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<AnimlistParseError> for BehaviorGenError {
    fn from(e: AnimlistParseError) -> Self {
        Self::Parse(e)
    }
}

impl From<HkxPackError> for BehaviorGenError {
    fn from(e: HkxPackError) -> Self {
        Self::Pack(e)
    }
}
