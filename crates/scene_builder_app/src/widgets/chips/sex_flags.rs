//! Chip-style selection widgets for the position cards.

use scene_builder_core::definitions::Sex;

use super::chip;
use crate::config::constants;

/// Male/Female/Futa independent toggles
pub fn sex_checkboxes(ui: &mut egui::Ui, sex: &mut Sex, futa_enabled: bool) -> bool {
    let mut changed = false;
    if chip::circle_chip(ui, sex.male, "Male", true).clicked() {
        sex.male = !sex.male;
        changed = true;
    }
    if chip::circle_chip(ui, sex.female, "Female", true).clicked() {
        sex.female = !sex.female;
        changed = true;
    }
    if chip::circle_chip(ui, sex.futa && futa_enabled, "Futa", futa_enabled).clicked()
        && futa_enabled
    {
        sex.futa = !sex.futa;
        changed = true;
    }
    if !futa_enabled && sex.futa {
        sex.futa = false;
        changed = true;
    }
    // At least one sex must stay selected.
    if !sex.male && !sex.female && !sex.futa {
        sex.male = true;
        changed = true;
    }
    changed
}

/// Submissive/Vampire/Unconscious actor state flags
pub fn state_flags(
    ui: &mut egui::Ui,
    submissive: &mut bool,
    vampire: &mut bool,
    dead: &mut bool,
    vampire_enabled: bool,
    roomy_labels: bool,
) -> bool {
    let mut changed = false;
    let sub_l = if roomy_labels { "Submissive" } else { "Sub" };
    let dead_l = if roomy_labels { "Unconscious" } else { "Uncon" };

    if chip::circle_chip(ui, *submissive, sub_l, true)
        .on_hover_text(constants::INFO_FLAG_SUBMISSIVE)
        .clicked()
    {
        *submissive = !*submissive;
        changed = true;
    }
    if chip::circle_chip(ui, *vampire, "Vampire", vampire_enabled)
        .on_hover_text(constants::INFO_FLAG_VAMPIRE)
        .clicked()
        && vampire_enabled
    {
        *vampire = !*vampire;
        changed = true;
    }
    if !vampire_enabled && *vampire {
        *vampire = false;
        changed = true;
    }
    if chip::circle_chip(ui, *dead, dead_l, true)
        .on_hover_text(constants::INFO_FLAG_UNCONSCIOUS)
        .clicked()
    {
        *dead = !*dead;
        changed = true;
    }
    changed
}
