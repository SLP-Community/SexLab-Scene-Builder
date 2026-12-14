//! Clean-room FNIS Behavior.hkx generation for AnimLists.

mod animlist;
mod error;
mod generate;
pub mod hkx;
mod paths;
mod race_events;
mod xml_graph;

#[cfg(test)]
mod tests;

pub use error::{AnimlistParseError, BehaviorGenError, HkxFileError, HkxPackError};
pub use generate::{
    generate_behavior_for_list, generate_behavior_to, generate_behaviors_under, keep_behavior_xml,
    set_keep_behavior_xml,
};
pub use paths::{behavior_path_for_list, pack_name_from_list};
