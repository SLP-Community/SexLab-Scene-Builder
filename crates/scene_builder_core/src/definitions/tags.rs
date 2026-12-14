//! Scene, stage and position tags, kept separate from one another.

use super::InterType;

pub fn normalize_tag(tag: &str) -> String {
    tag.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase()
}

pub fn tags_equal(a: &str, b: &str) -> bool {
    normalize_tag(a) == normalize_tag(b)
}

pub fn contains_tag(list: &[String], tag: &str) -> bool {
    list.iter().any(|t| tags_equal(t, tag))
}

pub fn reject_if_reserved(tag: &str) -> Result<(), String> {
    if InterType::parse(tag).is_some() {
        Err(format!(
            "\"{tag}\" is a reserved position tag and can't be used as a scene or stage tag."
        ))
    } else {
        Ok(())
    }
}

/// Display/grouping category of an official tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagCategory {
    // Scene/stage tags
    Pose,
    Context,
    Foreplay,
    Stimulation,
    Penetration,
    // Position tags
    InterMutual,
    InterActive,
    InterPassive,
}

/// One official tag: spelling, category and hover text.
#[derive(Debug, Clone, Copy)]
pub struct OfficialTag {
    pub name: &'static str,
    pub category: TagCategory,
    pub info: &'static str,
}

/// Official scene/stage tags. Position tags live in `InterType`; see [`all_official_tags`] for both.
pub const SCENE_TAGS: &[OfficialTag] = &[
    OfficialTag {
        name: "Behind",
        category: TagCategory::Pose,
        info: "",
    },
    OfficialTag {
        name: "Facing",
        category: TagCategory::Pose,
        info: "",
    },
    OfficialTag {
        name: "Sitting",
        category: TagCategory::Pose,
        info: "",
    },
    OfficialTag {
        name: "Standing",
        category: TagCategory::Pose,
        info: "",
    },
    OfficialTag {
        name: "Kneeling",
        category: TagCategory::Pose,
        info: "",
    },
    OfficialTag {
        name: "Lying",
        category: TagCategory::Pose,
        info: "",
    },
    OfficialTag {
        name: "Missionary",
        category: TagCategory::Pose,
        info: "Face-to-face position with one partner lying beneath the other.",
    },
    OfficialTag {
        name: "Doggy",
        category: TagCategory::Pose,
        info: "Rear-entry position with one partner on hands and knees.",
    },
    OfficialTag {
        name: "ProneBone",
        category: TagCategory::Pose,
        info: "Rear-entry position with the receiving partner lying flat, face down.",
    },
    OfficialTag {
        name: "Cowgirl",
        category: TagCategory::Pose,
        info: "Receiving partner straddles the other, facing them, on top.",
    },
    OfficialTag {
        name: "ReverseCowgirl",
        category: TagCategory::Pose,
        info: "Receiving partner straddles the other, facing away, on top.",
    },
    OfficialTag {
        name: "LotusPosition",
        category: TagCategory::Pose,
        info: "Seated, face-to-face position with legs wrapped around the partner.",
    },
    OfficialTag {
        name: "FaceSitting",
        category: TagCategory::Pose,
        info: "",
    },
    OfficialTag {
        name: "LeadIn",
        category: TagCategory::Context,
        info: "",
    },
    OfficialTag {
        name: "Penetration",
        category: TagCategory::Context,
        info: "",
    },
    OfficialTag {
        name: "Magic",
        category: TagCategory::Context,
        info: "Involves magical effects or spells (should have AnimObj).",
    },
    OfficialTag {
        name: "Toys",
        category: TagCategory::Context,
        info: "Involves use of sex-toys (should have AnimObj).",
    },
    OfficialTag {
        name: "Furniture",
        category: TagCategory::Context,
        info: "Involves use of furniture anim objects (should have AnimObj).",
    },
    OfficialTag {
        name: "InvisibleFurniture",
        category: TagCategory::Context,
        info: "Involves use of invisible furniture (should have Furniture).",
    },
    OfficialTag {
        name: "Dominant",
        category: TagCategory::Context,
        info: "Involves consensual dominanance of an actor (should have a sub).",
    },
    OfficialTag {
        name: "Forced",
        category: TagCategory::Context,
        info: "Involves non-consensual or coerced interaction (should have a sub).",
    },
    OfficialTag {
        name: "Humiliation",
        category: TagCategory::Context,
        info: "Involves degrading or humiliating content (should have a sub).",
    },
    OfficialTag {
        name: "Ryona",
        category: TagCategory::Context,
        info: "Involves violent or painful treatment of an actor (should have a sub).",
    },
    OfficialTag {
        name: "Gore",
        category: TagCategory::Context,
        info: "Involves graphic injury or blood (should have a sub).",
    },
    OfficialTag {
        name: "Asphyxiation",
        category: TagCategory::Context,
        info: "Involves choking an actor (should have a sub).",
    },
    OfficialTag {
        name: "Teasing",
        category: TagCategory::Foreplay,
        info: "",
    },
    OfficialTag {
        name: "Loving",
        category: TagCategory::Foreplay,
        info: "",
    },
    OfficialTag {
        name: "Holding",
        category: TagCategory::Foreplay,
        info: "",
    },
    OfficialTag {
        name: "Hugging",
        category: TagCategory::Foreplay,
        info: "",
    },
    OfficialTag {
        name: "Kissing",
        category: TagCategory::Foreplay,
        info: "",
    },
    OfficialTag {
        name: "Spooning",
        category: TagCategory::Foreplay,
        info: "Partners cuddling, lying side by side, one behind the other.",
    },
    OfficialTag {
        name: "Grinding",
        category: TagCategory::Foreplay,
        info: "Rhythmic body-to-body movement without penetration.",
    },
    OfficialTag {
        name: "Spanking",
        category: TagCategory::Foreplay,
        info: "One partner spanks the other (should have a sub).",
    },
    OfficialTag {
        name: "Masturbation",
        category: TagCategory::Stimulation,
        info: "Involves self-stimulation of one's own genitals.",
    },
    OfficialTag {
        name: "Fingering",
        category: TagCategory::Stimulation,
        info: "Involves stimulation of vulva, vagina, or anus using fingers.",
    },
    OfficialTag {
        name: "Handjob",
        category: TagCategory::Stimulation,
        info: "Involves stimulation of a partner's penis by hand.",
    },
    OfficialTag {
        name: "Footjob",
        category: TagCategory::Stimulation,
        info: "",
    },
    OfficialTag {
        name: "Buttjob",
        category: TagCategory::Stimulation,
        info: "",
    },
    OfficialTag {
        name: "Boobjob",
        category: TagCategory::Stimulation,
        info: "",
    },
    OfficialTag {
        name: "BreastSucking",
        category: TagCategory::Stimulation,
        info: "",
    },
    OfficialTag {
        name: "Oral",
        category: TagCategory::Stimulation,
        info: "Combine with either Blowjob or Cunnilingus.",
    },
    OfficialTag {
        name: "Blowjob",
        category: TagCategory::Stimulation,
        info: "",
    },
    OfficialTag {
        name: "Cunnilingus",
        category: TagCategory::Stimulation,
        info: "",
    },
    OfficialTag {
        name: "Deepthroat",
        category: TagCategory::Stimulation,
        info: "",
    },
    OfficialTag {
        name: "Facial",
        category: TagCategory::Stimulation,
        info: "Involves ejaculation onto a partner's face.",
    },
    OfficialTag {
        name: "Rimming",
        category: TagCategory::Stimulation,
        info: "Involves using mouth to stimulate partner's anus.",
    },
    OfficialTag {
        name: "Tribadism",
        category: TagCategory::Stimulation,
        info: "Involves scissoring, i.e. vulva-to-vulva contact.",
    },
    OfficialTag {
        name: "Fisting",
        category: TagCategory::Stimulation,
        info: "",
    },
    OfficialTag {
        name: "Anal",
        category: TagCategory::Penetration,
        info: "",
    },
    OfficialTag {
        name: "Vaginal",
        category: TagCategory::Penetration,
        info: "",
    },
    OfficialTag {
        name: "SixtyNine",
        category: TagCategory::Penetration,
        info: "Has mutual oral stimulation (Blowjob + Cunnilingus).",
    },
    OfficialTag {
        name: "Spitroast",
        category: TagCategory::Penetration,
        info: "Has actor on all fours, giving Oral whilst receiving Vaginal/Anal.",
    },
    OfficialTag {
        name: "ReverseSpitroast",
        category: TagCategory::Penetration,
        info: "Has actor lying, with others in Cowgirl + FaceSitting on top.",
    },
    OfficialTag {
        name: "DoublePenetration",
        category: TagCategory::Penetration,
        info: "Has actor receiving: Vaginal + Anal.",
    },
    OfficialTag {
        name: "TriplePenetration",
        category: TagCategory::Penetration,
        info: "Has actor receiving: Oral + Vaginal + Anal.",
    },
];

/// All official tags: scene/stage first, then position.
pub fn all_official_tags() -> impl Iterator<Item = OfficialTag> {
    SCENE_TAGS
        .iter()
        .copied()
        .chain(InterType::ALL.into_iter().map(|t| OfficialTag {
            name: t.as_str(),
            category: t.category(),
            info: t.description(),
        }))
}

/// Looks up any official tag (scene/stage or position), ignoring case and whitespace.
pub fn find_official_tag(tag: &str) -> Option<OfficialTag> {
    let key = normalize_tag(tag);
    all_official_tags().find(|t| normalize_tag(t.name) == key)
}

/// Official spelling of a scene or stage tag, or the trimmed input if custom.
pub fn canonical_tag(tag: &str) -> String {
    let key = normalize_tag(tag);
    SCENE_TAGS
        .iter()
        .find(|t| normalize_tag(t.name) == key)
        .map(|t| t.name.to_string())
        .unwrap_or_else(|| tag.trim().to_string())
}
