use super::ids::xml_escape;

/// `variables`: `(name, type)` pairs. `-AV<name>` sequences add a bool each.
pub(super) fn variable_value_set(id: &str, variables: &[(String, &str)]) -> String {
    let values: String = variables
        .iter()
        .map(|_| {
            "\n\t\t\t\t<hkobject>\n\t\t\t\t\t<hkparam name=\"value\">0</hkparam>\n\t\t\t\t</hkobject>"
                .to_string()
        })
        .collect();
    format!(
        r#"
		<hkobject name="{id}" class="hkbVariableValueSet" signature="0x27812d8d">
			<hkparam name="wordVariableValues" numelements="{}">{values}
			</hkparam>
			<hkparam name="quadVariableValues" numelements="0"></hkparam>
			<hkparam name="variantVariableValues" numelements="0"></hkparam>
		</hkobject>
"#,
        variables.len()
    )
}
pub(super) fn string_data(
    id: &str,
    event_names: &[String],
    variables: &[(String, &str)],
) -> String {
    let events: String = event_names
        .iter()
        .map(|e| format!("\n\t\t\t\t<hkcstring>{}</hkcstring>", xml_escape(e)))
        .collect();
    let var_names: String = variables
        .iter()
        .map(|(name, _)| format!("\n\t\t\t\t<hkcstring>{}</hkcstring>", xml_escape(name)))
        .collect();
    format!(
        r#"
		<hkobject name="{id}" class="hkbBehaviorGraphStringData" signature="0xc713064e">
			<hkparam name="eventNames" numelements="{}">{events}
			</hkparam>
			<hkparam name="attributeNames" numelements="1">
				<hkcstring>AttrWM</hkcstring>
			</hkparam>
			<hkparam name="variableNames" numelements="{}">{var_names}
			</hkparam>
			<hkparam name="characterPropertyNames" numelements="0"></hkparam>
		</hkobject>
"#,
        event_names.len(),
        variables.len()
    )
}
pub(super) fn graph_data(
    id: &str,
    var_values: &str,
    string_data: &str,
    event_count: usize,
    variables: &[(String, &str)],
) -> String {
    let mut event_infos = String::new();
    for _ in 0..event_count {
        event_infos.push_str(
            r#"
				<hkobject>
					<hkparam name="flags">0</hkparam>
				</hkobject>"#,
        );
    }
    let mut variable_infos = String::new();
    for (_, ty) in variables {
        variable_infos.push_str(&format!(
            r#"
				<hkobject>
					<hkparam name="role">
						<hkobject>
							<hkparam name="role">ROLE_DEFAULT</hkparam>
							<hkparam name="flags">0</hkparam>
						</hkobject>
					</hkparam>
					<hkparam name="type">{ty}</hkparam>
				</hkobject>"#
        ));
    }
    format!(
        r#"
		<hkobject name="{id}" class="hkbBehaviorGraphData" signature="0x95aca5d">
			<hkparam name="attributeDefaults" numelements="1">
				0.000000
			</hkparam>
			<hkparam name="variableInfos" numelements="{}">{variable_infos}
			</hkparam>
			<hkparam name="characterPropertyInfos" numelements="0"></hkparam>
			<hkparam name="eventInfos" numelements="{event_count}">{event_infos}
			</hkparam>
			<hkparam name="wordMinVariableValues" numelements="0"></hkparam>
			<hkparam name="wordMaxVariableValues" numelements="0"></hkparam>
			<hkparam name="variableInitialValues">{var_values}</hkparam>
			<hkparam name="stringData">{string_data}</hkparam>
		</hkobject>
"#,
        variables.len()
    )
}
pub(super) fn behavior_graph(id: &str, root_gen: &str, data: &str) -> String {
    format!(
        r#"
		<hkobject name="{id}" class="hkbBehaviorGraph" signature="0xb1218f86">
			<hkparam name="variableBindingSet">null</hkparam>
			<hkparam name="userData">0</hkparam>
			<hkparam name="name">FNISBehavior.hkb</hkparam>
			<hkparam name="variableMode">VARIABLE_MODE_DISCARD_WHEN_INACTIVE</hkparam>
			<hkparam name="rootGenerator">{root_gen}</hkparam>
			<hkparam name="data">{data}</hkparam>
		</hkobject>
"#
    )
}
pub(super) fn root_container(id: &str, graph: &str) -> String {
    format!(
        r#"
		<hkobject name="{id}" class="hkRootLevelContainer" signature="0x2772c11e">
			<hkparam name="namedVariants" numelements="1">
				<hkobject>
					<hkparam name="name">hkbBehaviorGraph</hkparam>
					<hkparam name="className">hkbBehaviorGraph</hkparam>
					<hkparam name="variant">{graph}</hkparam>
				</hkobject>
			</hkparam>
		</hkobject>
"#
    )
}
