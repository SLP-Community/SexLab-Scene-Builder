pub(super) fn blend_transition(id: &str) -> String {
    format!(
        r#"
		<hkobject name="{id}" class="hkbBlendingTransitionEffect" signature="0xfd8584fe">
			<hkparam name="variableBindingSet">null</hkparam>
			<hkparam name="userData">0</hkparam>
			<hkparam name="name">FNIS_06sec_BlendTransition</hkparam>
			<hkparam name="selfTransitionMode">SELF_TRANSITION_MODE_CONTINUE_IF_CYCLIC_BLEND_IF_ACYCLIC</hkparam>
			<hkparam name="eventMode">EVENT_MODE_PROCESS_ALL</hkparam>
			<hkparam name="duration">0.600000</hkparam>
			<hkparam name="toGeneratorStartTimeFraction">0.000000</hkparam>
			<hkparam name="flags">FLAG_IGNORE_FROM_WORLD_FROM_MODEL</hkparam>
			<hkparam name="endMode">END_MODE_NONE</hkparam>
			<hkparam name="blendCurve">BLEND_CURVE_SMOOTH</hkparam>
		</hkobject>
"#
    )
}
/// `is_sequence_root`: true for a sequence's root wildcard; only those set the nested-state flag.
pub(super) fn wildcard_transition(
    blend_id: &str,
    event_id: i32,
    to_state: i32,
    is_sequence_root: bool,
) -> String {
    let flags = if is_sequence_root {
        "FLAG_TO_NESTED_STATE_ID_IS_VALID|FLAG_IS_LOCAL_WILDCARD|FLAG_IS_GLOBAL_WILDCARD|FLAG_DISABLE_CONDITION"
    } else {
        "FLAG_DISABLE_CONDITION|FLAG_IS_GLOBAL_WILDCARD|FLAG_IS_LOCAL_WILDCARD"
    };
    format!(
        r#"
				<hkobject>
					<hkparam name="triggerInterval">
						<hkobject>
							<hkparam name="enterEventId">-1</hkparam>
							<hkparam name="exitEventId">-1</hkparam>
							<hkparam name="enterTime">0.000000</hkparam>
							<hkparam name="exitTime">0.000000</hkparam>
						</hkobject>
					</hkparam>
					<hkparam name="initiateInterval">
						<hkobject>
							<hkparam name="enterEventId">-1</hkparam>
							<hkparam name="exitEventId">-1</hkparam>
							<hkparam name="enterTime">0.000000</hkparam>
							<hkparam name="exitTime">0.000000</hkparam>
						</hkobject>
					</hkparam>
					<hkparam name="transition">{blend_id}</hkparam>
					<hkparam name="condition">null</hkparam>
					<hkparam name="eventId">{event_id}</hkparam>
					<hkparam name="toStateId">{to_state}</hkparam>
					<hkparam name="fromNestedStateId">0</hkparam>
					<hkparam name="toNestedStateId">0</hkparam>
					<hkparam name="priority">0</hkparam>
					<hkparam name="flags">{flags}</hkparam>
				</hkobject>"#
    )
}
/// Local wildcard: one entry per stage, shared by every state in a sequence.
/// Fires while any state in this state machine is active.
pub(super) fn local_wildcard_transition(blend_id: &str, event_id: i32, to_state: i32) -> String {
    format!(
        r#"
				<hkobject>
					<hkparam name="triggerInterval">
						<hkobject>
							<hkparam name="enterEventId">-1</hkparam>
							<hkparam name="exitEventId">-1</hkparam>
							<hkparam name="enterTime">0.000000</hkparam>
							<hkparam name="exitTime">0.000000</hkparam>
						</hkobject>
					</hkparam>
					<hkparam name="initiateInterval">
						<hkobject>
							<hkparam name="enterEventId">-1</hkparam>
							<hkparam name="exitEventId">-1</hkparam>
							<hkparam name="enterTime">0.000000</hkparam>
							<hkparam name="exitTime">0.000000</hkparam>
						</hkobject>
					</hkparam>
					<hkparam name="transition">{blend_id}</hkparam>
					<hkparam name="condition">null</hkparam>
					<hkparam name="eventId">{event_id}</hkparam>
					<hkparam name="toStateId">{to_state}</hkparam>
					<hkparam name="fromNestedStateId">0</hkparam>
					<hkparam name="toNestedStateId">0</hkparam>
					<hkparam name="priority">0</hkparam>
					<hkparam name="flags">FLAG_IS_LOCAL_WILDCARD|FLAG_DISABLE_CONDITION</hkparam>
				</hkobject>"#
    )
}
pub(super) fn transition_array(id: &str, count: usize, items: &str) -> String {
    format!(
        r#"
		<hkobject name="{id}" class="hkbStateMachineTransitionInfoArray" signature="0xe397b11e">
			<hkparam name="transitions" numelements="{count}">{items}
			</hkparam>
		</hkobject>
"#
    )
}
