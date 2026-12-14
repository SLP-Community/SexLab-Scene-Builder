//! Keyword lists used by the SLAL-converter tag repair rules (port of `Keywords` in
//! `slsb-convert.py`). All entries are lowercase and matched as substrings.

#[cfg(test)]
#[path = "../../../../tests/unit/project/slal/repair/keywords.rs"]
mod tests;

use std::sync::OnceLock;

use regex::Regex;

pub const DOMINANT: &[&str] = &[
    "rough",
    "bound",
    "dominant",
    "domsub",
    "femdom",
    "femaledomination",
    "maledom",
    "lezdom",
    "gaydom",
    "bdsm",
];

pub const FORCED: &[&str] = &[
    "force",
    "forced",
    "rape",
    "fbrape",
    "defeated",
    "conquering",
    "humiliation",
    "estrus",
];

/// Authors whose packs use only the `aggressive` tag to mean "forced".
pub const USES_ONLY_AGG_TAG: &[&str] = &[
    "leito",
    "kom",
    "flufyfox",
    "gs",
    "cobalt",
    "mastermike",
    "nya",
    "rydin",
    "nibbles",
    "anubs",
];

pub const UNCONSCIOUS: &[&str] = &["necro", "dead", "unconscious"];

pub const FUTA: &[&str] = &["futa", "futanari", "futaxfemale"];

pub const LEADIN: &[&str] = &[
    "kissing", "hugging", "holding", "loving", "foreplay", "lying", "kneeling", "cuddle", "sfw",
    "romance",
];

pub const NOT_LEADIN: &[&str] = &[
    "vaginal",
    "anal",
    "oral",
    "blowjob",
    "cunnilingus",
    "forced",
    "sex",
    "masturbation",
];

pub const FURNITURE: &[&str] = &[
    "alchemywb",
    "bed",
    "bench",
    "cage",
    "chair",
    "coffin",
    "counter",
    "couch",
    "desk",
    "doublebed",
    "doublebeds",
    "drawer",
    "dwemerchair",
    "enchantingwb",
    "furn",
    "furotub",
    "gallows",
    "haybale",
    "javtable",
    "lowtable",
    "necrochair",
    "pillory",
    "pillorylow",
    "pole",
    "rpost",
    "shack",
    "sofa",
    "spike",
    "table",
    "throne",
    "torturerack",
    "tub",
    "wall",
    "wheel",
    "woodenpony",
    "workbench",
    "xcross",
];

/// Interaction tags HentaiRim (SLATE) codes expand into; stripped from the scene level.
pub const HENTAIRIM_TAGS: &[&str] = &[
    "kissing",
    "stimulation",
    "handjob",
    "footjob",
    "boobjob",
    "blowjob",
    "cunnilingus",
    "oral",
    "cowgirl",
    "vaginal",
    "anal",
    "spitroast",
    "doublepenetration",
    "triplepenetration",
];

/// Interaction tags ASL (SLATE) codes expand into; stripped from the scene level.
pub const ASL_TAGS: &[&str] = &[
    "oral",
    "vaginal",
    "anal",
    "spitroast",
    "doublepenetration",
    "triplepenetration",
];

/// Creature races whose body is always female, regardless of the position's stated sex
/// (used by `ActorUtils.relax_creature_gender`).
pub const FEM_CRE_BODY_ONLY: &[&str] = &[
    "Chicken",
    "Goat",
    "Cow",
    "Seeker",
    "Wispmother",
    "Hagraven",
    "Spriggan",
    "Flame Atronach",
];

/// Furniture categories used by `StageUtils.process_scene_furniture`'s `invisfurn` rule, as
/// `(category, [`Furniture`](crate::definitions::Furniture) variant names)`. Pass a
/// variant name to `crate::definitions::Furniture::from_str`.
pub const ALLOWED_FURN: &[(&str, &[&str])] = &[
    ("beds", &["BedRoll", "BedDouble", "BedSingle"]),
    ("walls", &["Wall", "Railing"]),
    (
        "crafting",
        &[
            "CraftCookingPot",
            "CraftAlchemy",
            "CraftEnchanting",
            "CraftSmithing",
            "CraftAnvil",
            "CraftWorkbench",
            "CraftGrindstone",
        ],
    ),
    ("tables", &["Table", "TableCounter"]),
    (
        "chairs",
        &[
            "Chair",
            "ChairCommon",
            "ChairWood",
            "ChairBar",
            "ChairNoble",
            "ChairMisc",
        ],
    ),
    ("benches", &["Bench", "BenchNoble", "BenchMisc"]),
    ("thrones", &["Throne", "ThroneRiften", "ThroneNordic"]),
    ("contraptions", &["XCross", "Pillory"]),
];

/// Looks up a furniture category's variant names by name (`"beds"`, `"chairs"`, ...), as added
/// in [`ALLOWED_FURN`].
pub fn allowed_furn(category: &str) -> Option<&'static [&'static str]> {
    ALLOWED_FURN
        .iter()
        .find(|(name, _)| *name == category)
        .map(|(_, variants)| *variants)
}

/// Matches `Base Scale 1.5`-style scene-name markers (used by `ActorUtils.process_pos_scaling`).
/// Group 2 is the scale value.
pub fn bigguy_pattern() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(base\s?scale)\s?(\d+\.\d+)").expect("static regex is valid")
    })
}

/// Matches `Set Scale 1.5`-style scene-name markers (used by `ActorUtils.process_pos_scaling`).
/// Group 2 (the scale value) is optional, matching the Python.
pub fn scaling_pattern() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(set\s?scale)\s?(\d+(?:\.\d+)?)?").expect("static regex is valid")
    })
}

/// Matches a SLAnim `sources.txt` `anim_dir("...")` directive; group 1 is the directory name
/// (used by `Editors.find_animdirname`).
pub fn dir_name_pattern() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?i)anim_dir\("([^"]*)"\)"#).expect("static regex is valid"))
}
