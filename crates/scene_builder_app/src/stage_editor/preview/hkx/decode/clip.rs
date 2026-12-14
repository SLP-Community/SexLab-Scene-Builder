//! `Clip`: a decoded animation you can sample at any time.

use crate::stage_editor::preview::hkx::pose::{quat_nlerp, quat_normalize, Xform};

use super::block::read_block;
use super::spline::Track;

enum Data {
    Spline {
        blocks: Vec<Vec<Track>>,
        block_duration: f32,
        frame_duration: f32,
    },
    Frames {
        frames: usize,
        xf: Vec<Xform>,
    },
}

/// A decoded animation clip, ready to sample.
pub struct Clip {
    pub duration: f32,
    pub num_tracks: usize,
    track_to_bone: Vec<i16>,
    data: Data,
}

impl Clip {
    /// Bone driven by `track`. An empty binding means track i drives bone i.
    pub fn bone_of_track(&self, track: usize) -> usize {
        self.track_to_bone
            .get(track)
            .map(|&b| b.max(0) as usize)
            .unwrap_or(track)
    }

    /// True if at least one track drives a bone of a skeleton with `bones` bones.
    /// Extra tracks beyond the skeleton are fine (the game ignores them); a clip
    /// where none map (e.g. a creature animation) is not.
    pub fn fits(&self, bones: usize) -> bool {
        (0..self.num_tracks).any(|t| self.bone_of_track(t) < bones)
    }

    /// Local transform of every track at `time` seconds (clamped to the clip).
    pub fn sample(&self, time: f32) -> Vec<Xform> {
        let time = time.clamp(0.0, self.duration.max(0.0));
        match &self.data {
            Data::Spline {
                blocks,
                block_duration,
                frame_duration,
            } => {
                let bi = if *block_duration > 0.0 {
                    ((time / block_duration) as usize).min(blocks.len() - 1)
                } else {
                    0
                };
                let u = (time - bi as f32 * block_duration) / frame_duration;
                blocks[bi]
                    .iter()
                    .map(|t| Xform {
                        t: t.pos.at(u),
                        r: quat_normalize(t.rot.at(u)),
                    })
                    .collect()
            }
            Data::Frames { frames, xf } => {
                if *frames == 0 || self.num_tracks == 0 {
                    return vec![Xform::default(); self.num_tracks];
                }
                let f = if *frames > 1 && self.duration > 0.0 {
                    time / self.duration * (*frames - 1) as f32
                } else {
                    0.0
                };
                let f0 = (f.floor() as usize).min(frames - 1);
                let f1 = (f0 + 1).min(frames - 1);
                let a = f - f0 as f32;
                (0..self.num_tracks)
                    .map(|t| {
                        let (x0, x1) =
                            (&xf[f0 * self.num_tracks + t], &xf[f1 * self.num_tracks + t]);
                        Xform {
                            t: [
                                x0.t[0] + (x1.t[0] - x0.t[0]) * a,
                                x0.t[1] + (x1.t[1] - x0.t[1]) * a,
                                x0.t[2] + (x1.t[2] - x0.t[2]) * a,
                            ],
                            r: quat_nlerp(x0.r, x1.r, a),
                        }
                    })
                    .collect()
            }
        }
    }
}

pub fn build_clip(
    duration: f32,
    num_tracks: usize,
    num_float_tracks: usize,
    track_to_bone: Vec<i16>,
    spline: Option<SplineParams<'_>>,
    frames: Option<Vec<Xform>>,
) -> Result<Clip, String> {
    let data = if let Some(s) = spline {
        if s.endian != 0 {
            return Err("big-endian spline data is not supported".into());
        }
        if s.offsets.is_empty() {
            return Err("spline animation has no blocks".into());
        }
        if !(s.frame_duration > 0.0) {
            return Err("spline animation has no frame duration".into());
        }
        let mut blocks = Vec::with_capacity(s.offsets.len());
        for &off in s.offsets {
            blocks.push(read_block(
                s.data,
                off as usize,
                num_tracks,
                num_float_tracks,
            )?);
        }
        Data::Spline {
            blocks,
            block_duration: s.block_duration,
            frame_duration: s.frame_duration,
        }
    } else {
        let xf = frames.unwrap_or_default();
        Data::Frames {
            frames: xf.len() / num_tracks.max(1),
            xf,
        }
    };
    Ok(Clip {
        duration,
        num_tracks,
        track_to_bone,
        data,
    })
}

pub struct SplineParams<'a> {
    pub data: &'a [u8],
    pub offsets: &'a [u32],
    pub block_duration: f32,
    pub frame_duration: f32,
    pub endian: i32,
}
