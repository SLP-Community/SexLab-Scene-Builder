//! Position-tag guessing, ported from `GuessPosTags` in `slsb-convert.py`.
//!
//! For scenes whose source gave no per-position interaction tags, this infers
//! `aOral`/`pOral`, `aVaginal`/`pVaginal` and `aAnal`/`pAnal` on each stage position from the
//! scene tags and the actor line-up (who is male/female/futa, creature, submissive).
//!
//! Differences from the Python, all deliberate:
//! - The Python's global `StoredData.pos_counts` is the pure value [`PosCounts`].
//! - `'postagged'` is added to the scene tags by the caller
//!   ([`repair_scene`](super::pipeline::repair_scene)), which also owns the original
//!   `if 'postagged' not in scene_tags` gate.
//! - A stage with more positions than the scene has actors is truncated instead of raising
//!   `IndexError`.

#[cfg(test)]
#[path = "../../../../tests/unit/project/slal/repair/guess_pos_tags.rs"]
mod tests;

use super::tag_utils::bulk_add;
use crate::project::package::scene::position::Position;
use crate::project::package::scene::position_info::PositionInfo;
use crate::project::package::scene::stage::Stage;

/// Actor line-up summary, ported from `StageUtils.update_pos_counts`.
///
/// `cre_count` counts creature males and females only (a creature that is futa-only is not
/// counted), same as the Python.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PosCounts {
    pub male: u32,
    pub female: u32,
    pub futa_only: u32,
    pub human_male: u32,
    pub cre_male: u32,
    pub human_female: u32,
    pub cre_female: u32,
    pub cre_count: u32,
    pub straight: bool,
    pub gay: bool,
    pub lesbian: bool,
    pub futa_w_male: bool,
    pub futa_w_female: bool,
    pub futa_w_futa: bool,
}

impl PosCounts {
    pub fn from_positions(scene_positions: &[PositionInfo]) -> Self {
        let mut c = Self::default();
        for p in scene_positions {
            let is_human = p.race == "Human";
            if p.sex.male {
                c.male += 1;
                if is_human {
                    c.human_male += 1;
                } else {
                    c.cre_male += 1;
                }
            }
            if p.sex.female {
                c.female += 1;
                if is_human {
                    c.human_female += 1;
                } else {
                    c.cre_female += 1;
                }
            }
            if p.sex.futa && !p.sex.male && !p.sex.female {
                c.futa_only += 1;
            }
        }
        c.cre_count = c.cre_male + c.cre_female;
        let (m, f, u) = (c.male, c.female, c.futa_only);
        c.straight = m > 0 && f > 0 && u == 0;
        c.gay = m > 1 && f == 0 && u == 0;
        c.lesbian = m == 0 && f > 1 && u == 0;
        c.futa_w_male = m > 0 && f == 0 && u > 0;
        c.futa_w_female = m == 0 && f > 0 && u > 0;
        c.futa_w_futa = m == 0 && f == 0 && u > 1;
        c
    }
}

/// One actor as the guessing rules see it.
#[derive(Debug, Clone, Copy)]
struct Actor {
    pos_num: usize,
    male: bool,
    female: bool,
    /// futa and neither male nor female
    futa: bool,
    sub: bool,
    human: bool,
}

impl Actor {
    fn new(pos_num: usize, info: &PositionInfo) -> Self {
        Self {
            pos_num,
            male: info.sex.male,
            female: info.sex.female,
            futa: info.sex.futa && !info.sex.male && !info.sex.female,
            sub: info.submissive,
            human: info.race == "Human",
        }
    }
}

/// Scene-wide facts shared by every actor.
struct Ctx<'a> {
    counts: &'a PosCounts,
    is_sub_scene: bool,
    has_creatures: bool,
}

impl Ctx<'_> {
    /// Same-sex fallback: the submissive one, else (with creatures) the non-human, else
    /// anyone but the first actor.
    fn by_rank(&self, a: &Actor) -> bool {
        if self.is_sub_scene {
            a.sub
        } else if self.has_creatures {
            !a.human
        } else {
            a.pos_num > 0
        }
    }

    /// futa-with-X cases: the futa, or (with creatures) the non-human.
    fn futa_or_creature(&self, a: &Actor) -> bool {
        if self.has_creatures {
            !a.human
        } else {
            a.futa
        }
    }
}

/// Whether this actor's mouth is the active party (`aOral`) rather than the receiver.
fn is_mouth_active(a: &Actor, c: &Ctx, tag_cun: bool, tag_bj: bool) -> bool {
    let k = c.counts;
    // Like the Python, a cunnilingus-only scene that matches none of its rules returns false
    // rather than falling through to the blowjob rules.
    if tag_cun && !tag_bj {
        if k.straight || k.futa_w_male {
            return a.male;
        }
        if k.futa_w_female {
            return c.futa_or_creature(a);
        }
        if k.lesbian || k.futa_w_futa {
            return c.by_rank(a);
        }
    } else {
        if k.straight || k.futa_w_female {
            return a.female;
        }
        if k.futa_w_male {
            return c.futa_or_creature(a);
        }
        if k.gay || k.lesbian || k.futa_w_futa {
            return c.by_rank(a);
        }
    }
    false
}

/// Whether this actor's genital is the active (penetrating) party (`aVaginal`/`aAnal`).
fn is_pp_active(a: &Actor, c: &Ctx, tag_vaginal: bool, tag_anal: bool, tag_toys: bool) -> bool {
    let k = c.counts;
    if k.straight || k.futa_w_female {
        a.male || a.futa
    } else if k.futa_w_male && tag_vaginal {
        a.male
    } else if (k.futa_w_male && tag_anal)
        || (k.gay && tag_anal)
        || k.futa_w_futa
        || (k.lesbian && tag_toys)
    {
        if c.is_sub_scene {
            !a.sub
        } else {
            a.pos_num > 0
        }
    } else {
        false
    }
}

/// Guesses the missing position tags on every stage. Only position tags are written; scene
/// tags are read-only.
pub fn guess_missing_pos_tags(
    scene_tags: &[String],
    scene_positions: &[PositionInfo],
    stages: &mut [Stage],
    is_sub_scene: bool,
) {
    let counts = PosCounts::from_positions(scene_positions);
    for stage in stages {
        guess_stage_pos_tags(
            scene_tags,
            scene_positions,
            &counts,
            is_sub_scene,
            &mut stage.positions,
        );
    }
}

/// Guesses the missing position tags for one stage. `counts` must be
/// `PosCounts::from_positions(scene_positions)`.
pub fn guess_stage_pos_tags(
    scene_tags: &[String],
    scene_positions: &[PositionInfo],
    counts: &PosCounts,
    is_sub_scene: bool,
    positions: &mut [Position],
) {
    let has = |tag: &str| scene_tags.iter().any(|t| t == tag);
    let ctx = Ctx {
        counts,
        is_sub_scene,
        has_creatures: counts.cre_count > 0,
    };
    let male_slots: Vec<usize> = scene_positions
        .iter()
        .enumerate()
        .filter(|(_, p)| p.sex.male)
        .map(|(i, _)| i)
        .collect();

    // stage nature
    let n = positions.len();
    let tag_69 = has("sixtynine");
    let tag_oral = has("oral") && !tag_69;
    let tag_bj = has("blowjob") && !tag_69;
    let tag_cun = has("cunnilingus") && !tag_69;
    let tag_vaginal = has("vaginal");
    let tag_anal = has("anal");
    let tag_toys = has("toys");
    let tag_sr = (has("spitroast") || (tag_oral && (tag_anal || tag_vaginal))) && n >= 3;
    let tag_dp = (has("doublepenetration") || (tag_vaginal && tag_anal && !tag_oral)) && n >= 3;
    let tag_tp = (has("triplepenetration") || (tag_oral && tag_vaginal && tag_anal)) && n >= 4;

    for (pos_num, stage_pos) in positions.iter_mut().enumerate() {
        let Some(info) = scene_positions.get(pos_num) else {
            continue;
        };
        let actor = Actor::new(pos_num, info);
        let mouth_active = is_mouth_active(&actor, &ctx, tag_cun, tag_bj);
        let pp_active = is_pp_active(&actor, &ctx, tag_vaginal, tag_anal, tag_toys);
        let pos_tags = &mut stage_pos.tags;

        let oral = if mouth_active { "aOral" } else { "pOral" };
        let vaginal = if pp_active { "aVaginal" } else { "pVaginal" };
        let anal = if pp_active { "aAnal" } else { "pAnal" };

        if tag_69 {
            bulk_add(pos_tags, &["aOral", "pOral"]);
        }
        if !(tag_sr || tag_dp || tag_tp) {
            if tag_oral {
                bulk_add(pos_tags, &[oral]);
            } else if tag_vaginal {
                bulk_add(pos_tags, &[vaginal]);
            } else if tag_anal {
                bulk_add(pos_tags, &[anal]);
            }
        } else {
            match male_slots.iter().position(|&i| i == pos_num) {
                // female / futa
                None => {
                    if tag_oral {
                        bulk_add(pos_tags, &[oral]);
                    }
                    if tag_vaginal {
                        bulk_add(pos_tags, &[vaginal]);
                    }
                    if tag_anal {
                        bulk_add(pos_tags, &[anal]);
                    }
                }
                // male: role chosen by his order among the males
                Some(idx) => {
                    // The tp arm is only reachable via a bare `triplepenetration` tag: with
                    // oral+vaginal+anal, `tag_sr` is also true and wins (as in the Python).
                    if tag_sr {
                        let pen = if tag_vaginal { "aVaginal" } else { "aAnal" };
                        bulk_add(pos_tags, &[if idx == 1 { "aOral" } else { pen }]);
                    } else if tag_dp {
                        bulk_add(pos_tags, &[if idx == 0 { "aVaginal" } else { "aAnal" }]);
                    } else if tag_tp {
                        match idx {
                            0 => bulk_add(pos_tags, &["aVaginal"]),
                            1 => bulk_add(pos_tags, &["aAnal"]),
                            2 => bulk_add(pos_tags, &["aOral"]),
                            _ => {}
                        }
                    }
                }
            }
        }
    }
}
