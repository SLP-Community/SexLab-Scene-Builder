//! Shared value types and lookup tables used across the project/package model.

mod furniture_data;
mod furniture_flags;
mod inter_type;
mod nano_id;
mod node;
mod offset;
mod sex;
mod stripping;

pub mod racekeys;
pub mod tags;

pub use furniture_data::FurnitureData;
pub use furniture_flags::{Furniture, as_furniture};
pub use inter_type::InterType;
pub use nano_id::NanoID;
pub use node::Node;
pub use offset::Offset;
pub use sex::Sex;
pub use stripping::Stripping;
