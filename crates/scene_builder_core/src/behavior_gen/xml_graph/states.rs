/// `BSIsActiveModifier` for a `-AV<name>` sequence wrapper.
/// Only `bIsActive0`/`bIsActive1` are bound; the other slots are unused.
pub(super) fn is_active_modifier(id: &str, name: &str, binding_set: &str) -> String {
    format!(
        r#"
		<hkobject name="{id}" class="BSIsActiveModifier" signature="0xb0fde45a">
			<hkparam name="variableBindingSet">{binding_set}</hkparam>
			<hkparam name="userData">2</hkparam>
			<hkparam name="name">{name}</hkparam>
			<hkparam name="enable">true</hkparam>
			<hkparam name="bIsActive0">false</hkparam>
			<hkparam name="bInvertActive0">false</hkparam>
			<hkparam name="bIsActive1">false</hkparam>
			<hkparam name="bInvertActive1">false</hkparam>
			<hkparam name="bIsActive2">false</hkparam>
			<hkparam name="bInvertActive2">false</hkparam>
			<hkparam name="bIsActive3">false</hkparam>
			<hkparam name="bInvertActive3">false</hkparam>
			<hkparam name="bIsActive4">false</hkparam>
			<hkparam name="bInvertActive4">false</hkparam>
		</hkobject>
"#
    )
}

/// `hkbModifierGenerator` wrapping a sequence's `_StM` behind a
/// `BSIsActiveModifier` for a `-AV<name>` sequence.
pub(super) fn modifier_generator(id: &str, name: &str, modifier: &str, generator: &str) -> String {
    format!(
        r#"
		<hkobject name="{id}" class="hkbModifierGenerator" signature="0x1f81fae6">
			<hkparam name="variableBindingSet">null</hkparam>
			<hkparam name="userData">1</hkparam>
			<hkparam name="name">{name}</hkparam>
			<hkparam name="modifier">{modifier}</hkparam>
			<hkparam name="generator">{generator}</hkparam>
		</hkobject>
"#
    )
}
pub(super) fn empty_clip_trigger_array(id: &str) -> String {
    format!(
        r#"
		<hkobject name="{id}" class="hkbClipTriggerArray" signature="0x59c23a0f">
			<hkparam name="triggers" numelements="0"></hkparam>
		</hkobject>
"#
    )
}

/// `triggers`: `(local_time, event_id, relative_to_end_of_clip)`.
pub(super) fn clip_trigger_array(id: &str, triggers: &[(f32, i32, bool)]) -> String {
    let mut items = String::new();
    for (time, event_id, from_end) in triggers {
        items.push_str(&format!(
            r#"
				<hkobject>
					<hkparam name="localTime">{time:.6}</hkparam>
					<hkparam name="event">
						<hkobject>
							<hkparam name="id">{event_id}</hkparam>
							<hkparam name="payload">null</hkparam>
						</hkobject>
					</hkparam>
					<hkparam name="relativeToEndOfClip">{from_end}</hkparam>
					<hkparam name="acyclic">false</hkparam>
					<hkparam name="isAnnotation">false</hkparam>
				</hkobject>"#
        ));
    }
    format!(
        r#"
		<hkobject name="{id}" class="hkbClipTriggerArray" signature="0x59c23a0f">
			<hkparam name="triggers" numelements="{}">{items}
			</hkparam>
		</hkobject>
"#,
        triggers.len()
    )
}

pub(super) fn clip_generator(
    id: &str,
    name: &str,
    anim_path: &str,
    triggers: &str,
    mode: &str,
) -> String {
    format!(
        r#"
		<hkobject name="{id}" class="hkbClipGenerator" signature="0x333b85b9">
			<hkparam name="variableBindingSet">null</hkparam>
			<hkparam name="userData">0</hkparam>
			<hkparam name="name">{name}</hkparam>
			<hkparam name="animationName">{anim_path}</hkparam>
			<hkparam name="triggers">{triggers}</hkparam>
			<hkparam name="cropStartAmountLocalTime">0.000000</hkparam>
			<hkparam name="cropEndAmountLocalTime">0.000000</hkparam>
			<hkparam name="startTime">0.000000</hkparam>
			<hkparam name="playbackSpeed">1.000000</hkparam>
			<hkparam name="enforcedDuration">0.000000</hkparam>
			<hkparam name="userControlledTimeFraction">0.000000</hkparam>
			<hkparam name="animationBindingIndex">-1</hkparam>
			<hkparam name="mode">{mode}</hkparam>
			<hkparam name="flags">0</hkparam>
		</hkobject>
"#
    )
}
pub(super) fn state_info(
    id: &str,
    enter: &str,
    exit: &str,
    generator: &str,
    name: &str,
    state_id: i32,
    transitions: &str,
) -> String {
    format!(
        r#"
		<hkobject name="{id}" class="hkbStateMachineStateInfo" signature="0xed7f9d0">
			<hkparam name="variableBindingSet">null</hkparam>
			<hkparam name="listeners" numelements="0"></hkparam>
			<hkparam name="enterNotifyEvents">{enter}</hkparam>
			<hkparam name="exitNotifyEvents">{exit}</hkparam>
			<hkparam name="transitions">{transitions}</hkparam>
			<hkparam name="generator">{generator}</hkparam>
			<hkparam name="name">{name}</hkparam>
			<hkparam name="stateId">{state_id}</hkparam>
			<hkparam name="probability">1.000000</hkparam>
			<hkparam name="enable">true</hkparam>
		</hkobject>
"#
    )
}
pub(super) fn state_machine(
    id: &str,
    name: &str,
    start_state_id: i32,
    states: &str,
    state_count: usize,
    wildcard: &str,
) -> String {
    format!(
        r#"
		<hkobject name="{id}" class="hkbStateMachine" signature="0x816c1dcb">
			<hkparam name="variableBindingSet">null</hkparam>
			<hkparam name="userData">0</hkparam>
			<hkparam name="name">{name}</hkparam>
			<hkparam name="eventToSendWhenStateOrTransitionChanges">
				<hkobject>
					<hkparam name="id">-1</hkparam>
					<hkparam name="payload">null</hkparam>
				</hkobject>
			</hkparam>
			<hkparam name="startStateChooser">null</hkparam>
			<hkparam name="startStateId">{start_state_id}</hkparam>
			<hkparam name="returnToPreviousStateEventId">-1</hkparam>
			<hkparam name="randomTransitionEventId">-1</hkparam>
			<hkparam name="transitionToNextHigherStateEventId">-1</hkparam>
			<hkparam name="transitionToNextLowerStateEventId">-1</hkparam>
			<hkparam name="syncVariableIndex">-1</hkparam>
			<hkparam name="wrapAroundStateId">false</hkparam>
			<hkparam name="maxSimultaneousTransitions">32</hkparam>
			<hkparam name="startStateMode">START_STATE_MODE_DEFAULT</hkparam>
			<hkparam name="selfTransitionMode">SELF_TRANSITION_MODE_NO_TRANSITION</hkparam>
			<hkparam name="states" numelements="{state_count}">
				{states}
			</hkparam>
			<hkparam name="wildcardTransitions">{wildcard}</hkparam>
		</hkobject>
"#
    )
}
