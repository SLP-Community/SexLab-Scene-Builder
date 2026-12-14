//! Reading skeletons and animation clips from disk (`.hkx`).

use havok_classes::Classes;
use serde_hkx_features::ClassMap;
use std::path::Path;

use super::decode::clip::{build_clip, Clip, SplineParams};
use super::pose::{Skeleton, Xform};

const PACKFILE_MAGIC: [u8; 8] = [0x57, 0xE0, 0xE0, 0x57, 0x10, 0xC0, 0xC0, 0x10];
const TAGFILE_MAGIC: [u8; 4] = [0xCA, 0xB0, 0x0D, 0x1E];

/// The serde-hkx parser recurses deeply; give it room.
const PARSE_STACK: usize = 64 * 1024 * 1024;

fn parse(bytes: &[u8]) -> Result<ClassMap<'_>, String> {
    if bytes.len() >= 4 && bytes[..4] == TAGFILE_MAGIC {
        return Err("this is a Havok tagfile, only packfile .hkx is supported".into());
    }
    if bytes.len() < 8 || bytes[..8] != PACKFILE_MAGIC {
        return Err("not a Havok packfile (.hkx)".into());
    }
    serde_hkx::from_bytes(bytes).map_err(|e| format!("HKX parse error: {e}"))
}

fn skeleton_from_hkx(bytes: &[u8]) -> Result<Skeleton, String> {
    let map = parse(bytes)?;
    // The body skeleton comes first in skeleton.hkx, the ragdoll after it.
    for class in map.values() {
        if let Classes::hkaSkeleton(s) = class {
            let reference = s
                .m_referencePose
                .iter()
                .map(|q| Xform {
                    t: [q.transition.x, q.transition.y, q.transition.z],
                    r: [
                        q.quaternion.x,
                        q.quaternion.y,
                        q.quaternion.z,
                        q.quaternion.scaler,
                    ],
                })
                .collect::<Vec<_>>();
            let names = s
                .m_bones
                .iter()
                .map(|b| b.m_name.as_str().to_string())
                .collect::<Vec<_>>();
            if names.is_empty()
                || reference.len() != names.len()
                || s.m_parentIndices.len() != names.len()
            {
                return Err("skeleton data is inconsistent".into());
            }
            return Ok(Skeleton {
                names,
                parents: s.m_parentIndices.clone(),
                reference,
            });
        }
    }
    Err("no skeleton found in this file (is it a skeleton.hkx?)".into())
}

fn clip_from_hkx(bytes: &[u8]) -> Result<Clip, String> {
    let map = parse(bytes)?;

    let binding = map
        .values()
        .find_map(|c| match c {
            Classes::hkaAnimationBinding(b) => Some(b.m_transformTrackToBoneIndices.clone()),
            _ => None,
        })
        .unwrap_or_default();

    for class in map.values() {
        match class {
            Classes::hkaSplineCompressedAnimation(a) => {
                let tracks = a.parent.m_numberOfTransformTracks.max(0) as usize;
                let floats = a.parent.m_numberOfFloatTracks.max(0) as usize;
                let params = SplineParams {
                    data: &a.m_data,
                    offsets: &a.m_blockOffsets,
                    block_duration: a.m_blockDuration,
                    frame_duration: a.m_frameDuration,
                    endian: a.m_endian,
                };
                return build_clip(
                    a.parent.m_duration,
                    tracks,
                    floats,
                    binding,
                    Some(params),
                    None,
                );
            }
            Classes::hkaInterleavedUncompressedAnimation(a) => {
                let tracks = a.parent.m_numberOfTransformTracks.max(0) as usize;
                let xf = a
                    .m_transforms
                    .iter()
                    .map(|q| Xform {
                        t: [q.transition.x, q.transition.y, q.transition.z],
                        r: [
                            q.quaternion.x,
                            q.quaternion.y,
                            q.quaternion.z,
                            q.quaternion.scaler,
                        ],
                    })
                    .collect::<Vec<_>>();
                return build_clip(a.parent.m_duration, tracks, 0, binding, None, Some(xf));
            }
            _ => {}
        }
    }
    Err("no animation in this file (is it a behavior or skeleton?)".into())
}

/// Run `f` on a thread with a large stack.
fn on_big_stack<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let handle = std::thread::Builder::new()
        .name("hkx-preview-load".into())
        .stack_size(PARSE_STACK)
        .spawn(f)
        .map_err(|e| format!("could not start loader thread: {e}"))?;
    handle
        .join()
        .map_err(|_| "HKX loader thread panicked".to_string())?
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Load the human skeleton (`skeleton.hkx`).
pub fn load_skeleton(path: &Path) -> Result<Skeleton, String> {
    let bytes = read(path)?;
    on_big_stack(move || skeleton_from_hkx(&bytes))
}

/// Load one animation clip (`.hkx`).
pub fn load_clip(path: &Path) -> Result<Clip, String> {
    let bytes = read(path)?;
    on_big_stack(move || clip_from_hkx(&bytes))
}
