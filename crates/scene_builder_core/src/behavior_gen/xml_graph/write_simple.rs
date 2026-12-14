use super::data::{behavior_graph, graph_data, root_container, string_data, variable_value_set};
use super::ids::{IdGen, payload_id_for, xml_escape};
use super::primitives::{event_prop_array, string_payload};
use super::states::{clip_generator, empty_clip_trigger_array, state_info, state_machine};
use super::transitions::{blend_transition, transition_array, wildcard_transition};
use crate::behavior_gen::animlist::AnimLine;

/// Build hk_2010.2.0-r1 XML for exclusively `b`-line AnimLists.
///
/// `fixed_events` must be the 11 race-specific FNIS reserved event names
/// (indices 0–10); animation events follow at 11+.
///
/// Object IDs and emission order follow the FNIS output format:
/// each anim reserves its state ID first; shared HeadTracking enter/exit are
/// created lazily on the first non-AO line; AO payloads are allocated after
/// the enter slot but emitted before the enter array; idles wildcard is
/// allocated before the blend effect but emitted after it; graph data is
/// allocated before variable/string data but emitted after them.
pub fn build_behavior_xml(pack_name: &str, lines: &[AnimLine], fixed_events: &[&str]) -> String {
    assert!(
        fixed_events.len() == 11,
        "FNIS fixed event table must have exactly 11 entries"
    );
    let mut ids = IdGen::new();
    let mut body = String::new();

    let root_id = ids.alloc();
    let graph_id = ids.alloc();
    let root_sm_id = ids.alloc();
    let idles_state_id = ids.alloc();
    let idles_sm_id = ids.alloc();

    let mut shared_enter_id: Option<String> = None;
    let mut shared_exit_id: Option<String> = None;
    let mut state_ids = Vec::new();
    let mut payload_cache: Vec<(String, String)> = Vec::new(); // (ao name, object id)

    for (state_index, line) in lines.iter().enumerate() {
        // FNIS reserves the state object ID before any of that anim's children.
        let state_id = ids.alloc();
        state_ids.push(state_id.clone());

        let mode = if line.is_acyclic() {
            "MODE_SINGLE_PLAY"
        } else {
            "MODE_LOOPING"
        };
        let clip_name = xml_escape(&format!("{}_{}", pack_name, line.file_stem()));
        let anim_path = xml_escape(&format!(r"Animations\{}\{}", pack_name, line.file));

        if line.has_anim_objects() {
            // enter ID reserved before new payloads (enter_id < first new payload).
            let enter_id = ids.alloc();
            let mut new_payloads: Vec<(String, String)> = Vec::new();
            let mut enter_events: Vec<(i32, Option<String>)> = vec![(4, None)];
            for ao in &line.anim_objects {
                let payload_id =
                    payload_id_for(&mut payload_cache, &mut new_payloads, &mut ids, ao);
                enter_events.push((2, Some(payload_id.clone())));
                enter_events.push((3, Some(payload_id)));
            }
            let exit_id = ids.alloc();

            let triggers_ref = if line.is_acyclic() || line.has_tn() {
                let trig_id = ids.alloc();
                // Emit triggers after enter/exit, before clip (md+a packs).
                for (pid, name) in &new_payloads {
                    body.push_str(&string_payload(pid, &xml_escape(name)));
                }
                body.push_str(&event_prop_array(&enter_id, &enter_events));
                body.push_str(&event_prop_array(&exit_id, &[(5, None), (1, None)]));
                body.push_str(&empty_clip_trigger_array(&trig_id));
                trig_id
            } else {
                for (pid, name) in &new_payloads {
                    body.push_str(&string_payload(pid, &xml_escape(name)));
                }
                body.push_str(&event_prop_array(&enter_id, &enter_events));
                body.push_str(&event_prop_array(&exit_id, &[(5, None), (1, None)]));
                "null".to_string()
            };

            let clip_id = ids.alloc();
            body.push_str(&clip_generator(
                &clip_id,
                &clip_name,
                &anim_path,
                &triggers_ref,
                mode,
            ));
            body.push_str(&state_info(
                &state_id,
                &enter_id,
                &exit_id,
                &clip_id,
                &xml_escape(&line.event),
                state_index as i32,
                "null",
            ));
        } else {
            let (enter_id, exit_id, emit_shared) = match (&shared_enter_id, &shared_exit_id) {
                (Some(e), Some(x)) => (e.clone(), x.clone(), false),
                _ => {
                    let e = ids.alloc();
                    let x = ids.alloc();
                    shared_enter_id = Some(e.clone());
                    shared_exit_id = Some(x.clone());
                    (e, x, true)
                }
            };

            let triggers_ref = if line.is_acyclic() || line.has_tn() {
                let trig_id = ids.alloc();
                if emit_shared {
                    body.push_str(&event_prop_array(&enter_id, &[(4, None)]));
                    body.push_str(&event_prop_array(&exit_id, &[(5, None)]));
                }
                body.push_str(&empty_clip_trigger_array(&trig_id));
                trig_id
            } else {
                if emit_shared {
                    body.push_str(&event_prop_array(&enter_id, &[(4, None)]));
                    body.push_str(&event_prop_array(&exit_id, &[(5, None)]));
                }
                "null".to_string()
            };

            let clip_id = ids.alloc();
            body.push_str(&clip_generator(
                &clip_id,
                &clip_name,
                &anim_path,
                &triggers_ref,
                mode,
            ));
            body.push_str(&state_info(
                &state_id,
                &enter_id,
                &exit_id,
                &clip_id,
                &xml_escape(&line.event),
                state_index as i32,
                "null",
            ));
        }
    }

    // Wildcard transition array ID before blend; emit blend then wildcard.
    let wildcard_id = ids.alloc();
    let blend_id = ids.alloc();
    body.push_str(&blend_transition(&blend_id));

    let mut transitions = String::new();
    for (i, _) in lines.iter().enumerate() {
        let event_id = fixed_events.len() as i32 + i as i32;
        transitions.push_str(&wildcard_transition(&blend_id, event_id, i as i32, false));
    }
    body.push_str(&transition_array(&wildcard_id, lines.len(), &transitions));

    let states_list = state_ids.join(" ");
    body.push_str(&state_machine(
        &idles_sm_id,
        "FNISIdlesBehavior",
        1, // Idles state machine always starts at state 1
        &states_list,
        lines.len(),
        &wildcard_id,
    ));

    body.push_str(&state_info(
        &idles_state_id,
        "null",
        "null",
        &idles_sm_id,
        "FNISIdles",
        0,
        "null",
    ));

    let root_wildcard_id = ids.alloc();
    body.push_str(&transition_array(&root_wildcard_id, 0, ""));

    body.push_str(&state_machine(
        &root_sm_id,
        "FNIS_RootBehavior",
        0,
        &idles_state_id,
        1,
        &root_wildcard_id,
    ));

    // Graph data ID before var/string; emit var, string, then graph data.
    let graph_data_id = ids.alloc();
    let var_values_id = ids.alloc();
    let string_data_id = ids.alloc();

    let variables: Vec<(String, &str)> = vec![
        ("bAnimationDriven".to_string(), "VARIABLE_TYPE_BOOL"),
        ("IsFNIS".to_string(), "VARIABLE_TYPE_INT32"),
    ];
    body.push_str(&variable_value_set(&var_values_id, &variables));

    let mut event_names = fixed_events.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    for line in lines {
        event_names.push(line.event.clone());
    }
    body.push_str(&string_data(&string_data_id, &event_names, &variables));
    body.push_str(&graph_data(
        &graph_data_id,
        &var_values_id,
        &string_data_id,
        event_names.len(),
        &variables,
    ));

    body.push_str(&behavior_graph(&graph_id, &root_sm_id, &graph_data_id));
    body.push_str(&root_container(&root_id, &graph_id));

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
