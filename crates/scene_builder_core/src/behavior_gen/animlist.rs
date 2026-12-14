use super::error::AnimlistParseError;

#[derive(Debug, Clone)]
pub struct AnimLine {
    pub anim_type: String,
    pub options: Vec<String>,
    pub event: String,
    pub file: String,
    pub anim_objects: Vec<String>,
    /// 1-based line number in the AnimList file.
    pub line_no: usize,
}

impl AnimLine {
    pub fn has_opt(&self, name: &str) -> bool {
        self.options.iter().any(|o| o.eq_ignore_ascii_case(name))
    }

    pub fn file_stem(&self) -> &str {
        let name = self.file.rsplit(['\\', '/']).next().unwrap_or(&self.file);
        name.strip_suffix(".hkx")
            .or_else(|| name.strip_suffix(".HKX"))
            .unwrap_or(name)
    }

    pub fn is_acyclic(&self) -> bool {
        self.has_opt("a")
    }

    pub fn has_tn(&self) -> bool {
        self.options.iter().any(|o| {
            let lower = o.to_ascii_lowercase();
            lower == "tn"
                || (lower.starts_with("tn") && lower[2..].chars().all(|c| c.is_ascii_digit()))
        })
    }

    /// `-ac` and `-ac1`.
    pub fn starts_camera(&self) -> bool {
        self.has_opt("ac") || self.has_opt("ac1")
    }

    /// `-ac` and `-ac0`.
    pub fn ends_camera(&self) -> bool {
        self.has_opt("ac") || self.has_opt("ac0")
    }

    /// `-T<event>/<seconds>` options. Negative seconds count from the end of the clip.
    pub fn triggers(&self) -> impl Iterator<Item = (&str, f32)> {
        self.options.iter().filter_map(|o| {
            let (event, time) = o.strip_prefix('T')?.rsplit_once('/')?;
            Some((event, time.parse().ok()?))
        })
    }

    pub fn has_anim_objects(&self) -> bool {
        self.has_opt("o") || !self.anim_objects.is_empty()
    }

    /// `-AV<varname>` option: forces a behavior-graph variable while this
    /// sequence's stage-1 state (and every other stage, via the shared
    /// `BSIsActiveModifier` wrapper around the sequence's `_StM`) is active.
    /// Returns `<varname>` without the `AV` prefix, e.g. `Some("bHumanoidFootIKDisable")`
    /// for `-AVbHumanoidFootIKDisable` or `-o,AVbHumanoidFootIKDisable`.
    pub fn av_variable(&self) -> Option<&str> {
        self.options.iter().find_map(|o| {
            if o.len() > 2 && o[..2].eq_ignore_ascii_case("av") {
                Some(&o[2..])
            } else {
                None
            }
        })
    }
}
/// Parse FNIS AnimList text into animation lines (skips comments / Version / blanks).
pub fn parse_animlist(text: &str) -> Result<Vec<AnimLine>, AnimlistParseError> {
    let mut out = Vec::new();
    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with('\'')
            || line.to_ascii_lowercase().starts_with("version")
        {
            continue;
        }
        out.push(parse_line(line, line_no)?);
    }
    Ok(out)
}

fn parse_line(line: &str, line_no: usize) -> Result<AnimLine, AnimlistParseError> {
    let err = |message: &str| AnimlistParseError {
        line: line_no,
        message: message.to_string(),
    };

    let mut tokens = line.split_whitespace();
    let type_tok = tokens.next().ok_or_else(|| err("empty line"))?;
    if type_tok.starts_with('-') {
        return Err(err("missing AnimType before options"));
    }

    let anim_type = type_tok.to_string();
    let next = tokens
        .next()
        .ok_or_else(|| err("missing AnimEvent or options"))?;

    let (options, event) = if next.starts_with('-') {
        let opts: Vec<String> = next[1..]
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        let event = tokens
            .next()
            .ok_or_else(|| err("missing AnimEvent"))?
            .to_string();
        (opts, event)
    } else {
        (Vec::new(), next.to_string())
    };

    let file = tokens
        .next()
        .ok_or_else(|| err("missing AnimFile"))?
        .to_string();
    let anim_objects: Vec<String> = tokens.map(|s| s.to_string()).collect();

    Ok(AnimLine {
        line_no,
        anim_type,
        options,
        event,
        file,
        anim_objects,
    })
}

/// One AnimList sequence: an `s` line and its `+` continuations, or a single `b` line.
pub type Sequence = Vec<AnimLine>;

/// Groups lines into sequences: `s` starts one, `+` continues the last one, `b` stands alone.
pub fn group_sequences(lines: &[AnimLine]) -> Result<Vec<Sequence>, AnimlistParseError> {
    let mut sequences: Vec<Sequence> = Vec::new();
    for line in lines {
        match line.anim_type.as_str() {
            "s" | "b" => sequences.push(vec![line.clone()]),
            "+" => match sequences.last_mut() {
                Some(seq) => seq.push(line.clone()),
                None => {
                    return Err(AnimlistParseError {
                        line: line.line_no,
                        message: "`+` continuation line before any `s` line".into(),
                    })
                }
            },
            other => {
                return Err(AnimlistParseError {
                    line: line.line_no,
                    message: format!("unsupported AnimList type `{other}`"),
                })
            }
        }
    }
    Ok(sequences)
}
