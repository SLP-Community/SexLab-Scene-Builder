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

/// Stable name and hover text for every `InterType` variant.
/// `TABLE[i]` must hold the variant with discriminant `i`.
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
    // Drives the position-tag checkbox list in the UI.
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

    /// Row for this variant in `TABLE`, checked against the discriminant in debug builds.
    fn table_entry(self) -> &'static (InterType, &'static str, &'static str) {
        let entry = &TABLE[self as usize];
        debug_assert_eq!(
            entry.0, self,
            "InterType::TABLE is out of sync with the enum declaration order"
        );
        entry
    }

    // Used for JSON (serde) and for `Position` tag storage.
    pub fn as_str(self) -> &'static str {
        self.table_entry().1
    }

    /// Parses a case-sensitive tag string. Returns `None` for anything that isn't a position tag.
    pub fn parse(s: &str) -> Option<InterType> {
        TABLE.iter().find(|(_, name, _)| *name == s).map(|(t, ..)| *t)
    }

    /// Integer discriminant used by the binary/SLAL export.
    pub fn as_i32(self) -> i32 {
        self as i32
    }

    /// Short checkbox label, e.g. `aVaginal` -> "Vaginal (active)". `bKissing` has no active/passive form.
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

    /// UI grouping, derived from the name prefix (`b` mutual, `a` active, `p` passive).
    pub fn category(self) -> TagCategory {
        match self.as_str().as_bytes()[0] {
            b'a' => TagCategory::InterActive,
            b'p' => TagCategory::InterPassive,
            _ => TagCategory::InterMutual,
        }
    }

    /// One-line tooltip for this position tag.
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
