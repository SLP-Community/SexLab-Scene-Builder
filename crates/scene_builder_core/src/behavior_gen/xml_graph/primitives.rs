pub(super) fn event_prop_array(id: &str, events: &[(i32, Option<String>)]) -> String {
    let mut items = String::new();
    for (eid, payload) in events {
        let p = payload.as_ref().map(|s| s.as_str()).unwrap_or("null");
        items.push_str(&format!(
            r#"
				<hkobject>
					<hkparam name="id">{eid}</hkparam>
					<hkparam name="payload">{p}</hkparam>
				</hkobject>"#
        ));
    }
    format!(
        r#"
		<hkobject name="{id}" class="hkbStateMachineEventPropertyArray" signature="0xb07b4388">
			<hkparam name="events" numelements="{}">{items}
			</hkparam>
		</hkobject>
"#,
        events.len()
    )
}

pub(super) fn string_payload(id: &str, data: &str) -> String {
    format!(
        r#"
		<hkobject name="{id}" class="hkbStringEventPayload" signature="0xed04256a">
			<hkparam name="data">{data}</hkparam>
		</hkobject>
"#
    )
}

/// `hkbVariableBindingSet` for a `-AV<name>` sequence wrapper: `bindings` is
/// `[(memberPath, variableIndex), ...]`, always `BINDING_TYPE_VARIABLE` with
/// no bit index. `memberClass`/`offsetInObjectPlusOne`/`offsetInArrayPlusOne`/
/// `rootVariableIndex`/`memberType`/`variableType`/`hasOutputBinding` are all
/// `SERIALIZE_IGNORED` in this class and are omitted, same as elsewhere in
/// this file.
pub(super) fn variable_binding_set(id: &str, bindings: &[(&str, i32)]) -> String {
    let mut items = String::new();
    for (member_path, variable_index) in bindings {
        items.push_str(&format!(
            r#"
				<hkobject>
					<hkparam name="memberPath">{member_path}</hkparam>
					<hkparam name="variableIndex">{variable_index}</hkparam>
					<hkparam name="bitIndex">-1</hkparam>
					<hkparam name="bindingType">BINDING_TYPE_VARIABLE</hkparam>
				</hkobject>"#
        ));
    }
    if !items.is_empty() {
        items.push_str("\n\t\t\t");
    }
    format!(
        r#"
		<hkobject name="{id}" class="hkbVariableBindingSet" signature="0x338ad4ff">
			<hkparam name="bindings" numelements="{}">{items}</hkparam>
			<hkparam name="indexOfBindingToEnable">-1</hkparam>
		</hkobject>
"#,
        bindings.len()
    )
}
