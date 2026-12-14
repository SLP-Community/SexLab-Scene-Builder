/// Escape text for Havok XML element bodies / attribute values.
/// No-op for typical FNIS event names (keeps byte-identical output).
pub(super) fn xml_escape(s: &str) -> String {
    if !s.bytes().any(|b| matches!(b, b'&' | b'<' | b'>' | b'"')) {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

pub(super) struct IdGen {
    next: u32,
}

impl IdGen {
    pub(super) fn new() -> Self {
        Self { next: 1 }
    }

    pub(super) fn alloc(&mut self) -> String {
        let id = self.next;
        self.next += 1;
        format!("#{id:04}")
    }
}

/// Shared AnimObject payload-cache lookup used by both `build_behavior_xml`
/// and `build_sequence_behavior_xml`. Looks up (or allocates) the
/// `hkbStringEventPayload` object id for an AnimObject name.
///
/// Names match case-insensitively; the first spelling seen is stored.
pub(super) fn payload_id_for(
    payload_cache: &mut Vec<(String, String)>,
    new_payloads: &mut Vec<(String, String)>,
    ids: &mut IdGen,
    ao: &str,
) -> String {
    if let Some((_, id)) = payload_cache.iter().find(|(n, _)| n.eq_ignore_ascii_case(ao)) {
        id.clone()
    } else {
        let id = ids.alloc();
        payload_cache.push((ao.to_string(), id.clone()));
        new_payloads.push((id.clone(), ao.to_string()));
        id
    }
}
