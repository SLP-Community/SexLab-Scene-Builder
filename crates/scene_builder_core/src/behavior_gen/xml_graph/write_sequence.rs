use super::{
    data::{behavior_graph, graph_data, root_container, string_data, variable_value_set},
    ids::{payload_id_for, xml_escape, IdGen},
    primitives::{event_prop_array, string_payload, variable_binding_set},
    states::{
        clip_generator, clip_trigger_array, is_active_modifier, modifier_generator, state_info,
        state_machine,
    },
    transitions::{
        blend_transition, local_wildcard_transition, transition_array, wildcard_transition,
    },
};
use crate::behavior_gen::animlist::{AnimLine, Sequence};
use std::collections::HashMap;

/// Build hk_2010.2.0-r1 XML for sequenced AnimLists (`s` lines with `+` continuations).
///
/// Layout:
/// - `FNIS_RootBehavior` holds each sequence's state directly. There is no Idles wrapper.
/// - Each sequence is a top-level `<start_event>_SARoot` state whose generator is its `<start_event>_StM` state machine.
/// - Stage 1 and re-enter are one state, `<start_event>_REENTER`, that plays stage 1's animation.
/// - Every state in a sequence's `_StM` shares one local-wildcard array, one entry per stage keyed on that stage's event.
/// - Clip triggers are `null` unless the stage has `-T<event>/<seconds>`. A last stage with one
///   also fires the default-state event and its `_DONE` event near the end of the clip.
/// - The merged stage-1 state fires HeadTrackingOff on enter. Only the last stage fires HeadTrackingOn on exit.
/// - The root wildcard enters each sequence on its plain stage-1 event. `_REENTER` is fired only inside the sequence.
///
/// SARoot is always wrapped as `hkbModifierGenerator` -> `BSIsActiveModifier` -> `_StM`, with or without `-AV`.
/// Without `-AV`, bIsActive0 binds only to `bAnimationDriven` and there is no bIsActive1.
/// Each distinct `-AV` variable adds one bool to the variable table, shared across sequences.
///
/// A stage with `-o` gets a private enter/exit array carrying its AnimObject events.
/// `-ac`/`-ac1` start the animated camera on enter; `-ac`/`-ac0` end it on exit.
/// AnimObject and camera payloads come from one behavior-wide cache.
///
/// Every `-AV` stage after the first has its clip behind its own unbound `BSIsActiveModifier`.
///
/// Event table: the 11 fixed events, one slot per stage (stage 1 uses `<event>_REENTER`),
/// then one plain stage-1 name and one `<last>_DONE` per sequence, then `-T` events.

/// First state ID of the sequence SARoot states; root wildcards use the same numbering.
const ROOT_STATE_ID_BASE: i32 = 99;

const CAMERA_PAYLOAD: &str = "Camera3rd [Cam3]";

/// Event names and their indices in the behavior's string-data table.
struct EventTable {
    names: Vec<String>,
    ids: HashMap<String, i32>,
}

impl EventTable {
    fn from_fixed(fixed: &[&str]) -> Self {
        let names: Vec<String> = fixed.iter().map(|s| s.to_string()).collect();
        let ids: HashMap<String, i32> = names
            .iter()
            .enumerate()
            .map(|(i, n)| (n.clone(), i as i32))
            .collect();
        Self { names, ids }
    }

    /// Returns the index of `name`, registering it first if it is new.
    fn register(&mut self, name: String) -> i32 {
        if let Some(&id) = self.ids.get(&name) {
            return id;
        }
        let id = self.names.len() as i32;
        self.names.push(name.clone());
        self.ids.insert(name, id);
        id
    }

    /// Index of `name`, or -1 if it was never registered.
    fn id_of(&self, name: &str) -> i32 {
        self.ids.get(name).copied().unwrap_or(-1)
    }
}

/// Behavior variables, in table order.
struct VariableTable {
    entries: Vec<(String, &'static str)>,
    ids: HashMap<String, i32>,
}

impl VariableTable {
    fn with_fixed() -> Self {
        let entries = vec![
            ("bAnimationDriven".to_string(), "VARIABLE_TYPE_BOOL"),
            ("IsFNIS".to_string(), "VARIABLE_TYPE_INT32"),
        ];
        let ids: HashMap<String, i32> = entries
            .iter()
            .enumerate()
            .map(|(i, (name, _))| (name.clone(), i as i32))
            .collect();
        Self { entries, ids }
    }

    /// Returns the index of a bool variable, adding it if it is new.
    fn register_bool(&mut self, name: &str) -> i32 {
        if let Some(&idx) = self.ids.get(name) {
            return idx;
        }
        let idx = self.entries.len() as i32;
        self.entries.push((name.to_string(), "VARIABLE_TYPE_BOOL"));
        self.ids.insert(name.to_string(), idx);
        idx
    }

    fn index_of(&self, name: &str) -> i32 {
        self.ids[name]
    }
}

/// Registers every event a sequence graph needs, in table order.
fn build_event_table(fixed: &[&str], sequences: &[Sequence]) -> EventTable {
    let mut events = EventTable::from_fixed(fixed);
    for seq in sequences.iter().filter(|s| !s.is_empty()) {
        for stage_index in 0..seq.len() {
            events.register(stage_event_name(seq, stage_index));
        }
    }
    for seq in sequences.iter().filter(|s| !s.is_empty()) {
        events.register(seq[0].event.clone());
    }
    for seq in sequences.iter().filter(|s| !s.is_empty()) {
        events.register(format!("{}_DONE", seq[seq.len() - 1].event));
    }
    for line in sequences.iter().flatten() {
        for (name, _) in line.triggers() {
            events.register(name.to_string());
        }
    }
    events
}

/// Event name for a stage. Stage 0 uses the `_REENTER` name.
fn stage_event_name(seq: &Sequence, stage_index: usize) -> String {
    if stage_index == 0 {
        format!("{}_REENTER", seq[0].event)
    } else {
        seq[stage_index].event.clone()
    }
}

/// Per-sequence values shared by its stages.
struct SeqCtx<'a> {
    pack_name: &'a str,
    seq: &'a Sequence,
    ao_churn: bool,
    any_ao: bool,
    trans_array_id: String,
}

/// State shared while emitting a whole sequence graph.
struct Builder {
    ids: IdGen,
    body: String,
    blend_id: String,
    events: EventTable,
    variables: VariableTable,
    shared_enter_id: Option<String>,
    shared_exit_id: Option<String>,
    payload_cache: Vec<(String, String)>,
    seq_state_ids: Vec<String>,
    root_entry: Vec<(String, usize)>,
}

impl Builder {
    fn new(ids: IdGen, blend_id: String, events: EventTable) -> Self {
        Self {
            ids,
            body: String::new(),
            blend_id,
            events,
            variables: VariableTable::with_fixed(),
            shared_enter_id: None,
            shared_exit_id: None,
            payload_cache: Vec::new(),
            seq_state_ids: Vec::new(),
            root_entry: Vec::new(),
        }
    }

    /// Emits one sequence: its SARoot wrapper, its `_StM` machine and its stages.
    fn emit_sequence(&mut self, pack_name: &str, seq: &Sequence) {
        let seq_state_id = self.ids.alloc();
        self.seq_state_ids.push(seq_state_id.clone());
        self.root_entry
            .push((seq[0].event.clone(), self.seq_state_ids.len() - 1));

        let mg_id = self.ids.alloc();
        let bsia_id = self.ids.alloc();
        let vbs_id = self.ids.alloc();
        let av_name = seq[0].av_variable().map(|name| name.to_string());
        let seq_sm_id = self.ids.alloc();
        let trans_array_id = self.ids.alloc();

        let ctx = SeqCtx {
            pack_name,
            seq,
            ao_churn: seq
                .windows(2)
                .any(|w| w[0].anim_objects != w[1].anim_objects),
            any_ao: seq.iter().any(|l| l.has_anim_objects()),
            trans_array_id: trans_array_id.clone(),
        };

        let mut stage_body = String::new();
        let mut stage_state_ids = Vec::new();
        for stage_index in 0..seq.len() {
            stage_state_ids.push(self.emit_stage(&ctx, stage_index, &mut stage_body));
        }

        let n = seq.len();
        let mut trans_items = String::new();
        for stage_index in 0..n {
            let ev = stage_event_name(seq, stage_index);
            trans_items.push_str(&local_wildcard_transition(
                &self.blend_id,
                self.events.id_of(&ev),
                stage_index as i32,
            ));
        }
        self.body
            .push_str(&transition_array(&trans_array_id, n, &trans_items));
        self.body.push_str(&stage_body);
        self.body.push_str(&state_machine(
            &seq_sm_id,
            &xml_escape(&format!("{}_StM", seq[0].event)),
            1, // Entered via the root wildcard, so this start state is rarely used.
            &stage_state_ids.join(" "),
            n,
            "null",
        ));

        // SARoot generator: MG around BSIsActiveModifier around StM.
        // Without `-AV`, bIsActive0 binds only to bAnimationDriven.
        let base = xml_escape(&seq[0].event);
        let driven_index = self.variables.index_of("bAnimationDriven");
        let bindings: Vec<(&str, i32)> = match av_name {
            Some(name) => {
                let av_index = self.variables.register_bool(&name);
                vec![("bIsActive0", av_index), ("bIsActive1", driven_index)]
            }
            None => vec![("bIsActive0", driven_index)],
        };
        self.body
            .push_str(&variable_binding_set(&vbs_id, &bindings));
        self.body.push_str(&is_active_modifier(
            &bsia_id,
            &format!("{base}_IsActive"),
            &vbs_id,
        ));
        self.body.push_str(&modifier_generator(
            &mg_id,
            &format!("{base}_MG"),
            &bsia_id,
            &seq_sm_id,
        ));
        self.body.push_str(&state_info(
            &seq_state_id,
            "null",
            "null",
            &mg_id,
            &xml_escape(&format!("{}_SARoot", seq[0].event)),
            ROOT_STATE_ID_BASE + self.seq_state_ids.len() as i32 - 1,
            "null",
        ));
    }

    /// Emits one stage state into `stage_body` and returns its state ID.
    fn emit_stage(&mut self, ctx: &SeqCtx, stage_index: usize, stage_body: &mut String) -> String {
        let line = &ctx.seq[stage_index];
        let n = ctx.seq.len();
        let state_id = self.ids.alloc();

        let mode = if line.is_acyclic() {
            "MODE_SINGLE_PLAY"
        } else {
            "MODE_LOOPING"
        };
        let clip_name = xml_escape(&format!("{}_{}", ctx.pack_name, line.file_stem()));
        let anim_path = xml_escape(&format!(r"Animations\{}\{}", ctx.pack_name, line.file));
        let state_name = xml_escape(&stage_event_name(ctx.seq, stage_index));

        let is_first = stage_index == 0;
        let is_last = stage_index == n - 1;
        let enter = self.stage_enter(line, is_first, stage_body);
        let exit = self.stage_exit(line, is_last, ctx, stage_body);

        let wrapper = (!is_first && line.av_variable().is_some())
            .then(|| (self.ids.alloc(), self.ids.alloc(), self.ids.alloc()));
        let triggers = self.stage_triggers(line, is_last, stage_body);

        let clip_id = self.ids.alloc();
        stage_body.push_str(&clip_generator(
            &clip_id, &clip_name, &anim_path, &triggers, mode,
        ));

        let generator = match wrapper {
            Some((mg_id, bsia_id, vbs_id)) => {
                let base = xml_escape(&line.event);
                stage_body.push_str(&variable_binding_set(&vbs_id, &[]));
                stage_body.push_str(&is_active_modifier(
                    &bsia_id,
                    &format!("{base}_IsActive"),
                    &vbs_id,
                ));
                stage_body.push_str(&modifier_generator(
                    &mg_id,
                    &format!("{base}_MG"),
                    &bsia_id,
                    &clip_id,
                ));
                mg_id
            }
            None => clip_id,
        };
        stage_body.push_str(&state_info(
            &state_id,
            &enter,
            &exit,
            &generator,
            &state_name,
            stage_index as i32,
            &ctx.trans_array_id,
        ));
        state_id
    }

    /// Enter array for a stage. Returns `null` when it has no events.
    fn stage_enter(&mut self, line: &AnimLine, is_first: bool, stage_body: &mut String) -> String {
        let has_ao = line.has_anim_objects();

        let mut enter_events: Vec<(i32, Option<String>)> = Vec::new();
        if is_first {
            enter_events.push((4, None));
        }
        let mut new_payloads: Vec<(String, String)> = Vec::new();
        if line.starts_camera() {
            let payload_id = payload_id_for(
                &mut self.payload_cache,
                &mut new_payloads,
                &mut self.ids,
                CAMERA_PAYLOAD,
            );
            enter_events.push((6, Some(payload_id)));
        }
        if has_ao {
            for ao in &line.anim_objects {
                let payload_id = payload_id_for(
                    &mut self.payload_cache,
                    &mut new_payloads,
                    &mut self.ids,
                    ao,
                );
                enter_events.push((2, Some(payload_id.clone())));
                enter_events.push((3, Some(payload_id)));
            }
        }

        if enter_events.is_empty() {
            "null".to_string()
        } else if has_ao || line.starts_camera() {
            // Private array: this stage's camera and AO events, plus HeadTrackingOff on stage 0.
            let id = self.ids.alloc();
            for (pid, name) in &new_payloads {
                stage_body.push_str(&string_payload(pid, &xml_escape(name)));
            }
            stage_body.push_str(&event_prop_array(&id, &enter_events));
            id
        } else {
            // Stage 0 without AO: the shared plain array.
            match self.shared_enter_id.clone() {
                Some(id) => id,
                None => {
                    let id = self.ids.alloc();
                    self.body.push_str(&event_prop_array(&id, &[(4, None)]));
                    self.shared_enter_id = Some(id.clone());
                    id
                }
            }
        }
    }

    /// Exit array for a stage. Returns `null` when it has no events.
    fn stage_exit(
        &mut self,
        line: &AnimLine,
        is_last: bool,
        ctx: &SeqCtx,
        stage_body: &mut String,
    ) -> String {
        let mut exit_events: Vec<(i32, Option<String>)> = Vec::new();
        if is_last {
            exit_events.push((5, None));
            if ctx.any_ao {
                exit_events.push((1, None));
            }
        } else if ctx.ao_churn {
            exit_events.push((1, None));
        }
        if line.ends_camera() {
            exit_events.push((7, None));
        }

        if exit_events.is_empty() {
            "null".to_string()
        } else if is_last && !ctx.any_ao && !line.ends_camera() {
            // Plain HeadTrackingOn exit, shared by every such last stage.
            match self.shared_exit_id.clone() {
                Some(id) => id,
                None => {
                    let id = self.ids.alloc();
                    self.body.push_str(&event_prop_array(&id, &[(5, None)]));
                    self.shared_exit_id = Some(id.clone());
                    id
                }
            }
        } else {
            let id = self.ids.alloc();
            stage_body.push_str(&event_prop_array(&id, &exit_events));
            id
        }
    }

    /// Clip trigger array for a stage. Returns `null` when it has no `-T` option.
    fn stage_triggers(&mut self, line: &AnimLine, is_last: bool, stage_body: &mut String) -> String {
        let own: Vec<(f32, i32, bool)> = line
            .triggers()
            .map(|(name, time)| (time, self.events.id_of(name), time < 0.0))
            .collect();
        if own.is_empty() {
            return "null".to_string();
        }
        let mut triggers = Vec::new();
        if is_last {
            let done = self.events.id_of(&format!("{}_DONE", line.event));
            triggers.extend([(-0.05, 0, true), (-0.3, done, true)]);
        }
        triggers.extend(own);
        let id = self.ids.alloc();
        stage_body.push_str(&clip_trigger_array(&id, &triggers));
        id
    }

    /// Emits the root state machine and its per-sequence wildcard transitions.
    fn emit_root(&mut self, root_sm_id: &str) {
        let wildcard_id = self.ids.alloc();
        let mut transitions = String::new();
        for (event_name, idx) in &self.root_entry {
            transitions.push_str(&wildcard_transition(
                &self.blend_id,
                self.events.id_of(event_name),
                ROOT_STATE_ID_BASE + *idx as i32,
                true,
            ));
        }
        self.body.push_str(&transition_array(
            &wildcard_id,
            self.root_entry.len(),
            &transitions,
        ));

        let states_list = self.seq_state_ids.join(" ");
        self.body.push_str(&state_machine(
            root_sm_id,
            "FNIS_RootBehavior",
            0,
            &states_list,
            self.seq_state_ids.len(),
            &wildcard_id,
        ));
    }

    /// Emits variable values, string data, graph data and the root objects.
    fn emit_graph(&mut self, root_id: &str, graph_id: &str, root_sm_id: &str) {
        let event_count = self.events.names.len();
        let graph_data_id = self.ids.alloc();
        let var_values_id = self.ids.alloc();
        let string_data_id = self.ids.alloc();
        self.body
            .push_str(&variable_value_set(&var_values_id, &self.variables.entries));
        self.body.push_str(&string_data(
            &string_data_id,
            &self.events.names,
            &self.variables.entries,
        ));
        self.body.push_str(&graph_data(
            &graph_data_id,
            &var_values_id,
            &string_data_id,
            event_count,
            &self.variables.entries,
        ));
        self.body
            .push_str(&behavior_graph(graph_id, root_sm_id, &graph_data_id));
        self.body.push_str(&root_container(root_id, graph_id));
    }
}

pub fn build_sequence_behavior_xml(
    pack_name: &str,
    sequences: &[Sequence],
    fixed_events: &[&str],
) -> String {
    let mut ids = IdGen::new();
    let root_id = ids.alloc();
    let graph_id = ids.alloc();
    let root_sm_id = ids.alloc();
    let blend_id = ids.alloc();
    let mut b = Builder::new(ids, blend_id, build_event_table(fixed_events, sequences));
    b.body.push_str(&blend_transition(&b.blend_id));

    for seq in sequences.iter().filter(|s| !s.is_empty()) {
        b.emit_sequence(pack_name, seq);
    }
    b.emit_root(&root_sm_id);
    b.emit_graph(&root_id, &graph_id, &root_sm_id);
    wrap_document(&root_id, &b.body)
}

fn wrap_document(root_id: &str, body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="ascii"?>
<hkpackfile classversion="8" contentsversion="hk_2010.2.0-r1" toplevelobject="{root_id}">

	<hksection name="__data__">

{body}
	</hksection>

</hkpackfile>
"#
    )
}
