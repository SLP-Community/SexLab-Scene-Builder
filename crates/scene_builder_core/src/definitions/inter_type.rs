use serde::{Deserialize, Serialize};

use crate::definitions::tags::TagCategory;

#[allow(non_camel_case_types)]
#[repr(i32)]
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash)]

pub enum InterType {
    bKissing = 0,
    aAnimObjFace = 1,
    pAnimObjFace = 2,
    aGrinding = 3,
    pGrinding = 4,
    aSuckingToes = 5,
    pSuckingToes = 6,
    aFootJob = 7,
    pFootJob = 8,
    aHandJob = 9,
    pHandJob = 10,
    aBoobJob = 11,
    pBoobJob = 12,
    aFacial = 13,
    pFacial = 14,
    aLickingShaft = 15,
    pLickingShaft = 16,
    aOral = 17,
    pOral = 18,
    aDeepthroat = 19,
    pDeepthroat = 20,
    aSkullfuck = 21,
    pSkullfuck = 22,
    aVaginal = 23,
    pVaginal = 24,
    aAnal = 25,
    pAnal = 26,
}

/// Single source of truth for every `InterType` variant's stable string name and
/// its hover description (the text shown in the tag picker).
/// NOTE: order must match declaration order above — `TABLE[i]` corresponds to
/// the variant whose discriminant is `i`.
const TABLE: [(InterType, &str, &str); 27] = [
    (
        InterType::bKissing,
        "bKissing",
        "Position involved in kissing interaction.",
    ),
    (
        InterType::aAnimObjFace,
        "aAnimObjFace",
        "Position licks/sucks the sex-toy on partner's crotch/hand.",
    ),
    (
        InterType::pAnimObjFace,
        "pAnimObjFace",
        "Position has sex-toy on crotch/hand that partner licks/sucks.",
    ),
    (
        InterType::aGrinding,
        "aGrinding",
        "Position's ass grinds against partner's crotch.",
    ),
    (
        InterType::pGrinding,
        "pGrinding",
        "Position's crotch is being grinded against by partner's ass.",
    ),
    (
        InterType::aSuckingToes,
        "aSuckingToes",
        "Position licks/sucks partner's toe/foot.",
    ),
    (
        InterType::pSuckingToes,
        "pSuckingToes",
        "Position's toes/foot is licked/sucked by partner.",
    ),
    (
        InterType::aFootJob,
        "aFootJob",
        "Position's feet move around partner's genital.",
    ),
    (
        InterType::pFootJob,
        "pFootJob",
        "Position's genital is stimulated by partner's feet.",
    ),
    (
        InterType::aHandJob,
        "aHandJob",
        "Position's hands move around partner's genital.",
    ),
    (
        InterType::pHandJob,
        "pHandJob",
        "Position's genital is stimulated by partner's hands.",
    ),
    (
        InterType::aBoobJob,
        "aBoobJob",
        "Position's breasts move around partner's penis.",
    ),
    (
        InterType::pBoobJob,
        "pBoobJob",
        "Position's penis is stimulated by partner's breasts.",
    ),
    (
        InterType::aFacial,
        "aFacial",
        "Position's climaxing genital is in front of partner's face.",
    ),
    (
        InterType::pFacial,
        "pFacial",
        "Position's face is in front of partner's climaxing genital.",
    ),
    (
        InterType::aLickingShaft,
        "aLickingShaft",
        "Position licks partner's penis.",
    ),
    (
        InterType::pLickingShaft,
        "pLickingShaft",
        "Position's penis/dildo is licked by partner.",
    ),
    (
        InterType::aOral,
        "aOral",
        "Position licks/sucks partner's genital.",
    ),
    (
        InterType::pOral,
        "pOral",
        "Position's genital is licked/sucked by partner.",
    ),
    (
        InterType::aDeepthroat,
        "aDeepthroat",
        "Position deep-throats partner's penis/dildo.",
    ),
    (
        InterType::pDeepthroat,
        "pDeepthroat",
        "Position's penis is deep-throated by partner.",
    ),
    (
        InterType::aSkullfuck,
        "aSkullfuck",
        "Position's penis/dildo is penetrating partner's skull (Gore).",
    ),
    (
        InterType::pSkullfuck,
        "pSkullfuck",
        "Position's skull is penetrated by partner's penis/dildo (Gore).",
    ),
    (
        InterType::aVaginal,
        "aVaginal",
        "Position's penis/dildo is penetrating partner's vagina.",
    ),
    (
        InterType::pVaginal,
        "pVaginal",
        "Position's vagina is penetrated by partner's penis/dildo.",
    ),
    (
        InterType::aAnal,
        "aAnal",
        "Position's penis/dildo is penetrating partner's anus.",
    ),
    (
        InterType::pAnal,
        "pAnal",
        "Position's anus is penetrated by partner's penis/dildo.",
    ),
];

impl InterType {
    // Use this to drive the position-tag checkbox list in the UI rather than hand-maintaining a parallel list.
    pub const ALL: [InterType; 27] = [
        InterType::bKissing,
        InterType::aAnimObjFace,
        InterType::pAnimObjFace,
        InterType::aGrinding,
        InterType::pGrinding,
        InterType::aSuckingToes,
        InterType::pSuckingToes,
        InterType::aFootJob,
        InterType::pFootJob,
        InterType::aHandJob,
        InterType::pHandJob,
        InterType::aBoobJob,
        InterType::pBoobJob,
        InterType::aFacial,
        InterType::pFacial,
        InterType::aLickingShaft,
        InterType::pLickingShaft,
        InterType::aOral,
        InterType::pOral,
        InterType::aDeepthroat,
        InterType::pDeepthroat,
        InterType::aSkullfuck,
        InterType::pSkullfuck,
        InterType::aVaginal,
        InterType::pVaginal,
        InterType::aAnal,
        InterType::pAnal,
    ];

    /// Look up this variant's row in `TABLE` by discriminant. `TABLE` is kept in
    /// declaration order so this is a direct index, with a debug-only check that
    /// the row actually matches (catches TABLE/enum drift in tests/debug builds).
    fn table_entry(self) -> &'static (InterType, &'static str, &'static str) {
        let entry = &TABLE[self as usize];
        debug_assert_eq!(
            entry.0, self,
            "InterType::TABLE is out of sync with the enum declaration order"
        );
        entry
    }

    // Stable string form; used both for JSON (via serde) and for the underlying `Vec<String>` tag storage on `Position`.
    pub fn as_str(self) -> &'static str {
        self.table_entry().1
    }

    /// Parse a tag string back into an `InterType`. Case-sensitive exact match against
    /// `as_str()` — position tags are a closed set, so anything that doesn't match one
    /// of these names is not a valid position tag.
    pub fn parse(s: &str) -> Option<InterType> {
        TABLE.iter().find(|(_, name, _)| *name == s).map(|(t, ..)| *t)
    }

    /// The integer discriminant, matching the native `InterType` enum values, for use
    /// when translating to the binary/SLAL export format.
    pub fn as_i32(self) -> i32 {
        self as i32
    }

    /// Short human-readable label for the checkbox list, e.g. `aVaginal` -> "Vaginal
    /// (active)". `bKissing` has no active/passive distinction.
    pub fn label(self) -> String {
        let name = self.as_str();
        if let Some(rest) = name.strip_prefix('b') {
            humanize(rest)
        } else if let Some(rest) = name.strip_prefix('a') {
            format!("{} (active)", humanize(rest))
        } else if let Some(rest) = name.strip_prefix('p') {
            format!("{} (passive)", humanize(rest))
        } else {
            name.to_string()
        }
    }

    /// Category used for grouping in the UI, derived from the name prefix
    /// (`b` = mutual, `a` = active, `p` = passive) so it can never drift from the name.
    pub fn category(self) -> TagCategory {
        match self.as_str().as_bytes()[0] {
            b'a' => TagCategory::InterActive,
            b'p' => TagCategory::InterPassive,
            _ => TagCategory::InterMutual,
        }
    }

    /// One-line explanation of what this position tag means, for tooltip / help text.
    pub fn description(self) -> &'static str {
        self.table_entry().2
    }
}

/// Splits a PascalCase tail like `SuckingToes` into `"Sucking Toes"`.
fn humanize(pascal: &str) -> String {
    let mut out = String::new();
    for (i, c) in pascal.chars().enumerate() {
        if i > 0 && c.is_uppercase() {
            out.push(' ');
        }
        out.push(c);
    }
    out
}
