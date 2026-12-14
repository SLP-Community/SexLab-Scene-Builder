//! List-editing helpers for tag collections. Matching is case-sensitive substring.

#[cfg(test)]
#[path = "../../../../tests/unit/project/slal/repair/tag_utils.rs"]
mod tests;

/// Appends each non-empty haystack source to `out`, separated by `;`.
fn push_joined<S: AsRef<str>>(out: &mut String, items: &[S]) {
    for item in items {
        out.push_str(item.as_ref());
        out.push(';');
    }
}

/// True if any needle in `any` is a substring of `tags` (or of `extra` when `tags` misses).
pub fn if_any_found<T: AsRef<str>, E: AsRef<str>>(tags: &[T], any: &[&str], extra: &[E]) -> bool {
    let mut haystack = String::new();
    push_joined(&mut haystack, tags);
    if any.iter().any(|k| haystack.contains(*k)) {
        return true;
    }
    let mut extra_haystack = String::new();
    push_joined(&mut extra_haystack, extra);
    any.iter().any(|k| extra_haystack.contains(*k))
}

/// Adds each missing tag in `add` when its condition holds, re-checked per item.
pub fn if_then_add<L: AsRef<str>>(
    tags: &mut Vec<String>,
    lookup: &[L],
    any: &[&str],
    not_any: &[&str],
    add: &[&str],
) {
    for item in add {
        let missing = !tags.iter().any(|t| t == item);
        if missing
            && if_any_found(tags.as_slice(), any, lookup)
            && (not_any.is_empty() || !if_any_found::<_, &str>(tags.as_slice(), not_any, &[]))
        {
            tags.push((*item).to_string());
        }
    }
}

/// Adds `add` if absent and `any` is found in `list`.
pub fn if_in_then_add<L: AsRef<str>>(tags: &mut Vec<String>, list: &[L], any: &[&str], add: &str) {
    if !tags.iter().any(|t| t == add) && if_any_found::<_, &str>(list, any, &[]) {
        tags.push(add.to_string());
    }
}

/// Removes the first `remove` if present, when all of `all_in_tags` are present (exact match) and none of
/// `any_not_in_tags` is found (substring). An empty `any_not_in_tags` imposes no restriction.
pub fn if_then_remove(
    tags: &mut Vec<String>,
    all_in_tags: &[&str],
    any_not_in_tags: &[&str],
    remove: &str,
) {
    let Some(pos) = tags.iter().position(|t| t == remove) else {
        return;
    };
    let all_present = all_in_tags.iter().all(|a| tags.iter().any(|t| t == a));
    if all_present && !if_any_found::<_, &str>(tags.as_slice(), any_not_in_tags, &[]) {
        tags.remove(pos);
    }
}

/// Replaces `remove` with `add`: drops the first `remove`, then appends `add` if it is not
/// already present. Does nothing when `remove` is absent.
pub fn if_then_replace(tags: &mut Vec<String>, remove: &str, add: &str) {
    if let Some(pos) = tags.iter().position(|t| t == remove) {
        tags.remove(pos);
        if !tags.iter().any(|t| t == add) {
            tags.push(add.to_string());
        }
    }
}

/// Appends each non-empty item not already present.
pub fn bulk_add(tags: &mut Vec<String>, add: &[&str]) {
    for item in add {
        if !item.is_empty() && !tags.iter().any(|t| t == item) {
            tags.push((*item).to_string());
        }
    }
}

/// Removes the first occurrence of each listed item (absent items are ignored).
pub fn bulk_remove(tags: &mut Vec<String>, remove: &[&str]) {
    for item in remove {
        if let Some(pos) = tags.iter().position(|t| t == item) {
            tags.remove(pos);
        }
    }
}

/// Removes exact duplicates, keeping the first occurrence and the original order.
pub fn remove_similar(tags: &mut Vec<String>) {
    let mut seen = std::collections::HashSet::new();
    tags.retain(|t| seen.insert(t.clone()));
}
