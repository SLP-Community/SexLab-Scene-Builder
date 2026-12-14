use super::editor_states::{StageEditorAction, StageEditorState};

pub(crate) fn try_validate(state: &mut StageEditorState) -> StageEditorAction {
    if state.is_branch_target && state.draft.extra.nav_text.trim().is_empty() {
        state.error = Some(
            "This stage is one of several paths branching from a previous stage, so it \
             needs navigation text for the player to read when choosing it."
                .to_string(),
        );
        return StageEditorAction::None;
    }
    for (i, pos) in state.draft.positions.iter().enumerate() {
        let event0 = pos.event.first().map(|s| s.trim()).unwrap_or("");
        if event0.is_empty() {
            state.error = Some(format!(
                "Position {} is missing its behavior file (.hkx)",
                i + 1
            ));
            return StageEditorAction::None;
        }
    }
    for (i, info) in state.positions_info.iter().enumerate() {
        if !info.sex.male && !info.sex.female && !info.sex.futa {
            state.error = Some(format!(
                "Position {} has no sex assigned. Every position needs at least one sex.",
                i + 1
            ));
            return StageEditorAction::None;
        }
    }
    for pos in &mut state.draft.positions {
        pos.anim_obj = normalize_anim_obj(&pos.anim_obj);
    }
    state.error = None;
    StageEditorAction::Update
}

pub(crate) fn normalize_anim_obj(raw: &str) -> String {
    raw.split(|c: char| c == ',' || c.is_whitespace())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(",")
}
