//! Evaluating a skeleton playing a clip at a moment in time.

use super::decode::clip::Clip;
use super::pose::Skeleton;

/// Joint positions of `skeleton` playing `clip` at `time`. Undriven bones keep their reference pose.
pub fn pose(skeleton: &Skeleton, clip: &Clip, time: f32) -> Vec<[f32; 3]> {
    let mut local = skeleton.reference.clone();
    for (track, x) in clip.sample(time).into_iter().enumerate() {
        let bone = clip.bone_of_track(track);
        if bone < local.len() {
            local[bone] = x;
        }
    }
    skeleton.joint_positions(&local)
}
