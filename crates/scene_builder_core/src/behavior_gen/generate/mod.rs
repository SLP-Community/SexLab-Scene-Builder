mod build;
mod dump;

#[cfg(test)]
pub(in crate::behavior_gen) use build::visit_lists;
pub use build::{generate_behavior_for_list, generate_behavior_to, generate_behaviors_under};
pub use dump::{keep_behavior_xml, set_keep_behavior_xml};
