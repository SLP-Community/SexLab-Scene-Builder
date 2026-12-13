//! Background loading (skeleton, clips) and keeping the actor list in line with the
//! stage editor and the file index.

use std::path::PathBuf;

use crate::window_stage::hkx_preview::load::{load_clip, load_skeleton};
use egui::Context;

use super::state::{Actor, ActorState, PreviewState, Shared, SkelPhase};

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
        let slot = st.actors.iter_mut().find(|a| {
            a.event == event
                && a.path.as_ref() == Some(&path)
                && matches!(a.state, ActorState::Loading)
        });
        if let Some(actor) = slot {
            actor.state = match result {
                Ok(clip) => ActorState::Ready(Box::new(clip)),
                Err(e) => ActorState::Failed(e),
            };
        }
        drop(st);
        ctx.request_repaint_of(sh.viewport);
    });
}

fn new_actor(sh: &Shared, ctx: &Context, event: String, path: Option<PathBuf>) -> Actor {
    if event.is_empty() {
        return Actor {
            event,
            path,
            state: ActorState::Empty,
        };
    }
    match path {
        None => Actor {
            event,
            path: None,
            state: ActorState::Missing,
        },
        Some(p) => {
            start_clip_load(sh, ctx, event.clone(), p.clone());
            Actor {
                event,
                path: Some(p),
                state: ActorState::Loading,
            }
        }
    }
}

/// How many decoded clips to keep around besides the ones on screen.
const CLIP_CACHE_MAX: usize = 6;

/// Bring the actor list in line with the stage editor and the file index.
pub(super) fn sync(sh: &Shared, st: &mut PreviewState, ctx: &Context) {
    let index_version = sh.index.version();
    let snap = sh.snapshot.lock().unwrap();
    if snap.version == st.seen_snapshot && index_version == st.seen_index {
        return;
    }
    st.seen_snapshot = snap.version;
    st.seen_index = index_version;

    // Anything that was shown or cached before can be reused (oldest first, so what is
    // left over can be cached in order).
    let mut old: Vec<Option<Actor>> = std::mem::take(&mut st.cache)
        .into_iter()
        .chain(std::mem::take(&mut st.actors))
        .map(Some)
        .collect();
    let mut next = Vec::with_capacity(snap.events.len());
    for (i, events) in snap.events.iter().enumerate() {
        let slot = if i == snap.active_tab {
            snap.active_event.min(events.len().saturating_sub(1))
        } else {
            0
        };
        // A suggestion hovered in this position's dropdown stands in for its field's value.
        let event = match &snap.hover {
            Some((tab, stem)) if *tab == i => stem.trim().to_string(),
            _ => events
                .get(slot)
                .map(|e| e.trim().to_string())
                .unwrap_or_default(),
        };
        let path = if event.is_empty() {
            None
        } else {
            sh.index.lookup(&event)
        };
        // Keep an actor (and its decoded clip) if nothing about it changed.
        let reused = old
            .iter_mut()
            .find(|a| {
                a.as_ref()
                    .map_or(false, |a| a.event == event && a.path == path)
            })
            .and_then(|a| a.take());
        next.push(match reused {
            Some(actor) => actor,
            None => new_actor(sh, ctx, event, path),
        });
    }
    st.actors = next;
    // Keep finished clips that just went off screen; unfinished loads are dropped (their
    // thread finds no matching actor and discards the result).
    st.cache = old
        .into_iter()
        .flatten()
        .filter(|a| matches!(a.state, ActorState::Ready(_)))
        .collect();
    if st.cache.len() > CLIP_CACHE_MAX {
        let excess = st.cache.len() - CLIP_CACHE_MAX;
        st.cache.drain(..excess);
    }
    st.active = snap.active_tab.min(st.actors.len().saturating_sub(1));
    st.fit = None;
}
