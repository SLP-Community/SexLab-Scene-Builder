//! Background loading (skeleton, clips) and keeping the actor list in line with the
//! stage editor and the file index.

use std::path::PathBuf;

use crate::stage_editor::preview::hkx::load::{load_clip, load_skeleton};
use egui::Context;

use super::state::{Actor, ActorState, Part, PreviewState, Shared, SkelPhase};

pub(super) fn start_skeleton_load(
    sh: &Shared,
    ctx: &Context,
    path: PathBuf,
    st: &mut PreviewState,
) {
    st.skel_gen += 1;
    let generation = st.skel_gen;
    st.skel = SkelPhase::Loading;
    st.fit = None;
    let sh = sh.clone();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let result = load_skeleton(&path);
        let mut st = sh.state.lock().unwrap();
        if st.skel_gen == generation {
            st.skel = match result {
                Ok(skeleton) => SkelPhase::Ready(skeleton),
                Err(e) => SkelPhase::Failed(e),
            };
            st.fit = None;
        }
        drop(st);
        ctx.request_repaint_of(sh.viewport);
    });
}

fn start_clip_load(sh: &Shared, ctx: &Context, event: String, path: PathBuf) {
    let sh = sh.clone();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let result = load_clip(&path);
        let mut st = sh.state.lock().unwrap();
        let slot = st.actors.iter_mut().flat_map(|a| a.parts.iter_mut()).find(|p| {
            p.event == event
                && p.path.as_ref() == Some(&path)
                && matches!(p.state, ActorState::Loading)
        });
        if let Some(part) = slot {
            part.state = match result {
                Ok(clip) => ActorState::Ready(Box::new(clip)),
                Err(e) => ActorState::Failed(e),
            };
        }
        drop(st);
        ctx.request_repaint_of(sh.viewport);
    });
}

fn new_part(sh: &Shared, ctx: &Context, event: String, path: Option<PathBuf>) -> Part {
    match path {
        None => Part {
            event,
            path: None,
            state: ActorState::Missing,
        },
        Some(p) => {
            start_clip_load(sh, ctx, event.clone(), p.clone());
            Part {
                event,
                path: Some(p),
                state: ActorState::Loading,
            }
        }
    }
}

/// How many decoded clips to keep around besides the ones on screen.
const CLIP_CACHE_MAX: usize = 12;

/// Bring the actor list in line with the stage editor and the file index.
pub(super) fn sync(sh: &Shared, st: &mut PreviewState, ctx: &Context) {
    let index_version = sh.index.version();
    let snap = sh.snapshot.lock().unwrap();
    if snap.version == st.seen_snapshot && index_version == st.seen_index {
        return;
    }
    st.seen_snapshot = snap.version;
    st.seen_index = index_version;

    // Any part that was shown or cached before can be reused (oldest first, so what is
    // left over can be cached in order).
    let mut old: Vec<Option<Part>> = std::mem::take(&mut st.cache)
        .into_iter()
        .chain(
            std::mem::take(&mut st.actors)
                .into_iter()
                .flat_map(|a| a.parts),
        )
        .map(Some)
        .collect();
    let mut next = Vec::with_capacity(snap.events.len());
    for (i, events) in snap.events.iter().enumerate() {
        // The position's events as the game would chain them. A suggestion hovered in
        // one of its dropdowns stands in for that field's value.
        let names: Vec<String> = events
            .iter()
            .enumerate()
            .map(|(slot, e)| match &snap.hover {
                Some((tab, hslot, stem)) if *tab == i && *hslot == slot => stem.trim().to_string(),
                _ => e.trim().to_string(),
            })
            .collect();
        // Only the first event is called; the rest follow it. Without a first one nothing plays.
        let names: Vec<String> = if names.first().map_or(true, |n| n.is_empty()) {
            Vec::new()
        } else {
            names.into_iter().filter(|n| !n.is_empty()).collect()
        };
        let mut parts = Vec::with_capacity(names.len());
        for event in names {
            let path = sh.index.lookup(&event);
            // Keep a part (and its decoded clip) if nothing about it changed.
            let reused = old
                .iter_mut()
                .find(|p| {
                    p.as_ref()
                        .map_or(false, |p| p.event == event && p.path == path)
                })
                .and_then(|p| p.take());
            parts.push(match reused {
                Some(part) => part,
                None => new_part(sh, ctx, event, path),
            });
        }
        next.push(Actor { parts });
    }
    st.actors = next;
    // Keep finished clips that just went off screen; unfinished loads are dropped (their
    // thread finds no matching part and discards the result).
    st.cache = old
        .into_iter()
        .flatten()
        .filter(|p| matches!(p.state, ActorState::Ready(_)))
        .collect();
    if st.cache.len() > CLIP_CACHE_MAX {
        let excess = st.cache.len() - CLIP_CACHE_MAX;
        st.cache.drain(..excess);
    }
    st.active = snap.active_tab.min(st.actors.len().saturating_sub(1));
    st.fit = None;
}
