use std::path::PathBuf;
use std::thread;

use egui::Context;
use log::{error, info};
use scene_builder_core::definitions::NanoID;
use scene_builder_core::{Progress, project};

use super::state::{DialogResult, ExportConfirm, SceneBuilderApp};
use crate::config::constants;
use crate::config::prefs::ExportScope;
use crate::widgets::progress_track::{ChannelProgress, JobEvent, JobUi};
use crate::widgets::toasts::ToastKind;

impl SceneBuilderApp {
    /// The one project-wide save: validates every scene in the project, then writes the project
    /// (a never-saved project, or Save As, asks for a file first).
    pub(crate) fn save_project(&mut self, ctx: &Context, save_as: bool) {
        if self.package.pack_name.trim().is_empty() {
            self.toasts.push(
                ctx,
                ToastKind::Error,
                "Missing Package Name",
                "Give your package a name before saving.",
            );
            return;
        }
        // The open scene is checked first; the first scene that fails blocks the save and is
        // opened, so the problem its toast reports is the one on screen.
        let mut scene_ids: Vec<NanoID> = self.package.scenes.keys().cloned().collect();
        if let Some(i) = self
            .selected_scene
            .as_ref()
            .and_then(|sel| scene_ids.iter().position(|id| id == sel))
        {
            let open = scene_ids.remove(i);
            scene_ids.insert(0, open);
        }
        for scene_id in scene_ids {
            if !self.store_scene(ctx, &scene_id) {
                if self.selected_scene.as_ref() != Some(&scene_id) {
                    self.select_scene(scene_id);
                }
                return;
            }
        }
        if !save_as && !self.package.pack_path.as_os_str().is_empty() {
            let path = self.package.pack_path.clone();
            match self.package.write(path) {
                Ok(()) => {
                    self.mark_clean();
                    self.status = "Saved".into();
                    self.status_bar_dismissed = false;
                }
                Err(e) => {
                    self.status = format!("Save failed: {e}");
                    self.status_bar_dismissed = false;
                    error!("{e}");
                }
            }
        } else {
            self.spawn_save_as_dialog();
        }
    }

    pub(crate) fn request_export(&mut self, kind: project::ExportKind) {
        if self.prefs.hide_export_clip_tip || self.prefs.include_hkx {
            self.spawn_export_dialog(kind);
        } else {
            self.export_confirm = Some(ExportConfirm::Tip {
                kind,
                dont_show: false,
            });
        }
    }

    pub(crate) fn export_dir_chosen(&mut self, path: PathBuf, kind: project::ExportKind) {
        // Unified export checks the one shared folder, not each pack's own.
        let write_roots = if self.prefs.export_scope == ExportScope::AllUnified {
            let root = self.unified_root(&path);
            match kind {
                project::ExportKind::Both => vec![root.join("SLSB"), root.join("SLAL")],
                _ => vec![root],
            }
        } else {
            self.package.resolve_export_paths(&path, kind).1
        };
        let would_merge = write_roots.iter().any(|p| project::dir_nonempty(p));
        if would_merge && !self.prefs.hide_export_merge_warn {
            self.export_confirm = Some(ExportConfirm::Merge {
                path,
                kind,
                dont_show: false,
            });
        } else {
            self.start_export(path, kind);
        }
    }

    // Shared folder for the unified export: {parent}/SLSB Conversions.
    fn unified_root(&self, parent: &std::path::Path) -> PathBuf {
        parent.join("SLSB Conversions")
    }

    pub(crate) fn start_export(&mut self, parent: PathBuf, kind: project::ExportKind) {
        let pack = self.package.clone();
        let unified = self.prefs.export_scope == ExportScope::AllUnified;
        // Unified: every pack soft-merges into this one folder instead of its own.
        let shared_root = unified.then(|| self.unified_root(&parent));
        // With "All projects", the other entries of the project dropdown are exported too.
        let others: Vec<(PathBuf, String)> = if self.prefs.export_scope != ExportScope::Selected {
            self.slal_candidates
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != self.slal_candidate_idx)
                .map(|(_, c)| c.clone())
                .collect()
        } else {
            Vec::new()
        };
        let options = self.slal_import_options();
        let export_opts = project::ExportOptions {
            include_hkx: self.prefs.include_hkx.then(|| self.hkx_index.clone()),
            include_slsb_json: self.prefs.include_slsb_json,
        };
        let tx = self.job_tx.clone();
        self.job = JobUi {
            active: true,
            title: "Export".into(),
            message: "Starting…".into(),
            fraction: 0.0,
        };
        thread::spawn(move || {
            let progress = ChannelProgress::new(tx.clone());
            progress.set_title("Export");
            progress.set_fraction(constants::PROGRESS_EXPORT_INITIAL);
            let total = others.len() + 1;
            let mut exported = 0usize;
            let mut last_root = PathBuf::new();
            let mut failures: Vec<String> = Vec::new();
            let mut report = project::ExportReport::default();

            progress.set_message("Writing the selected project…");
            progress.set_fraction(constants::PROGRESS_EXPORT_WRITING);
            match export_pack(&pack, &parent, shared_root.as_deref(), kind, &export_opts) {
                Ok((root, r)) => {
                    exported += 1;
                    last_root = root;
                    report.merge(r);
                }
                Err(e) => failures.push(format!("{}: {e}", pack.pack_name)),
            }

            for (i, (path, name)) in others.iter().enumerate() {
                progress.set_message(format!("Exporting {name}…").as_str());
                let done = (i + 1) as f32 / total as f32;
                progress.set_fraction(
                    constants::PROGRESS_EXPORT_WRITING
                        + (1.0 - constants::PROGRESS_EXPORT_WRITING) * done,
                );
                let result =
                    project::package::Package::import_slal_pack_with(path.clone(), None, &options)
                        .and_then(|other| {
                            export_pack(&other, &parent, shared_root.as_deref(), kind, &export_opts)
                        });
                match result {
                    Ok((root, r)) => {
                        exported += 1;
                        last_root = root;
                        report.merge(r);
                    }
                    Err(e) => failures.push(format!("{name}: {e}")),
                }
            }

            progress.set_fraction(1.0);
            progress.set_message("Done");
            let hkx_note = if export_opts.include_hkx.is_some() {
                let mut note = format!(" {} animation file(s) included.", report.hkx_copied);
                if !report.hkx_missing.is_empty() {
                    note.push_str(&format!(
                        " No .hkx found for {} event(s): {}.",
                        report.hkx_missing.len(),
                        summarize_missing(&report.hkx_missing),
                    ));
                }
                note
            } else {
                String::new()
            };
            let event = if !failures.is_empty() {
                JobEvent::Finished {
                    ok: false,
                    message: format!(
                        "Exported {exported} of {total} project(s). Failed: {}",
                        failures.join("; ")
                    ),
                }
            } else if total == 1 {
                JobEvent::Finished {
                    ok: true,
                    message: format!("Exported to {}.{hkx_note}", last_root.display()),
                }
            } else {
                JobEvent::Finished {
                    ok: true,
                    message: format!(
                        "Exported {total} projects to {}.{hkx_note}",
                        shared_root.as_deref().unwrap_or(&parent).display()
                    ),
                }
            };
            let _ = tx.send(event);
        });
    }

    /// Imports a SLAL pack from a folder or file. Extra packs found in the folder go to the sidebar dropdown.
    pub(crate) fn start_slal_import(&mut self, path: PathBuf) {
        let is_dir = path.is_dir();

        // The pack's animation files are what the HKX preview needs to find.
        let hkx_root = if is_dir {
            Some(path.clone())
        } else {
            project::slal::discovery::resolve_pack_root(&path)
        };
        if let Some(root) = hkx_root {
            self.add_hkx_root(root);
        }

        let options = self.slal_import_options();
        let tx = self.job_tx.clone();
        self.job = JobUi {
            active: true,
            title: "Import SLAL Dir".into(),
            message: if is_dir {
                "Scanning folder…".into()
            } else {
                "Reading SLAL JSON…".into()
            },
            fraction: constants::PROGRESS_IMPORT_INITIAL,
        };
        thread::spawn(move || {
            let progress = ChannelProgress::new(tx.clone());
            progress.set_title("Import SLAL Dir");

            let candidates: Vec<(PathBuf, String)> = if is_dir {
                progress.set_message("Scanning folder…");
                let paths = match project::slal::discovery::find_all_slal_jsons(&path) {
                    Ok(c) => c,
                    Err(e) => {
                        let _ = tx.send(JobEvent::Finished {
                            ok: false,
                            message: e,
                        });
                        return;
                    }
                };
                paths
                    .into_iter()
                    .map(|p| {
                        let name = project::slal::discovery::slal_pack_display_name(&p)
                            .unwrap_or_else(|| {
                                p.file_stem()
                                    .map(|s| s.to_string_lossy().into_owned())
                                    .unwrap_or_default()
                            });
                        (p, name)
                    })
                    .collect()
            } else {
                let name =
                    project::slal::discovery::slal_pack_display_name(&path).unwrap_or_else(|| {
                        path.file_stem()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_default()
                    });
                vec![(path.clone(), name)]
            };

            progress.set_message("Reading SLAL JSON…");
            match project::package::Package::import_slal_pack_with(
                candidates[0].0.clone(),
                Some(&progress),
                &options,
            ) {
                Ok(pack) => {
                    let n = pack.scenes.len();
                    let _ = tx.send(JobEvent::PackageUpdated {
                        package: pack,
                        message: format!("Imported {n} scene(s) from SLAL pack"),
                        dirty: false, // Fresh SLAL import: new baseline, not an unsaved edit.
                        slal_candidates: candidates,
                        slal_candidate_idx: 0,
                    });
                }
                Err(e) => {
                    let _ = tx.send(JobEvent::Finished {
                        ok: false,
                        message: e,
                    });
                }
            }
        });
    }

    /// Re-import a different pack from the already-scanned `slal_candidates` list.
    pub(crate) fn switch_slal_candidate(&mut self, idx: usize) {
        let Some((path, _)) = self.slal_candidates.get(idx).cloned() else {
            return;
        };
        let candidates = self.slal_candidates.clone();
        let options = self.slal_import_options();
        let tx = self.job_tx.clone();
        self.job = JobUi {
            active: true,
            title: "Import SLAL Dir".into(),
            message: "Reading SLAL JSON…".into(),
            fraction: constants::PROGRESS_IMPORT_INITIAL,
        };
        thread::spawn(move || {
            let progress = ChannelProgress::new(tx.clone());
            progress.set_title("Import SLAL Dir");
            progress.set_message("Reading SLAL JSON…");
            match project::package::Package::import_slal_pack_with(path, Some(&progress), &options)
            {
                Ok(pack) => {
                    let n = pack.scenes.len();
                    let _ = tx.send(JobEvent::PackageUpdated {
                        package: pack,
                        message: format!("Imported {n} scene(s) from SLAL pack"),
                        dirty: false,
                        slal_candidates: candidates,
                        slal_candidate_idx: idx,
                    });
                }
                Err(e) => {
                    let _ = tx.send(JobEvent::Finished {
                        ok: false,
                        message: e,
                    });
                }
            }
        });
    }

    pub(crate) fn start_enrich_fnis(&mut self, paths: Vec<PathBuf>) {
        // FNIS lists sit in the folder with the animations they list.
        for dir in paths.iter().filter_map(|p| p.parent()) {
            self.add_hkx_root(dir.to_path_buf());
        }
        let mut pack = self.package.clone();
        let candidates = self.slal_candidates.clone();
        let candidate_idx = self.slal_candidate_idx;
        let tx = self.job_tx.clone();
        self.job = JobUi {
            active: true,
            title: "Enrich FNIS".into(),
            message: "Reading AnimLists…".into(),
            fraction: constants::PROGRESS_ENRICH_FNIS,
        };
        thread::spawn(move || {
            let progress = ChannelProgress::new(tx.clone());
            progress.set_title("Enrich FNIS");
            progress.set_message("Applying…");
            match pack.enrich_from_fnis_animlists(&paths) {
                Ok(summary) => {
                    let msg = summary.message_fnis();
                    let _ = tx.send(JobEvent::PackageUpdated {
                        package: pack,
                        message: msg,
                        dirty: true, // Enrich-in-place modifies the working package.
                        slal_candidates: candidates,
                        slal_candidate_idx: candidate_idx,
                    });
                }
                Err(e) => {
                    let _ = tx.send(JobEvent::Finished {
                        ok: false,
                        message: e,
                    });
                }
            }
        });
    }

    pub(crate) fn poll_channels(&mut self, ctx: &Context) {
        while let Ok(ev) = self.job_rx.try_recv() {
            match ev {
                JobEvent::Progress {
                    title,
                    message,
                    fraction,
                } => {
                    self.job.active = true;
                    self.job.title = title;
                    self.job.message = message;
                    self.job.fraction = fraction;
                }
                JobEvent::Finished { ok, message } => {
                    self.job.active = false;
                    self.status = message.clone();
                    if !ok {
                        error!("{message}");
                    } else {
                        info!("{message}");
                    }
                }
                JobEvent::PackageUpdated {
                    package,
                    message,
                    dirty,
                    slal_candidates,
                    slal_candidate_idx,
                } => {
                    let t0 = std::time::Instant::now();
                    self.package = package;
                    if dirty {
                        self.mark_dirty();
                    } else {
                        self.mark_clean();
                    }
                    self.reset_edit_history();
                    self.slal_candidates = slal_candidates;
                    self.slal_candidate_idx = slal_candidate_idx;
                    self.job.active = false;
                    self.close_stage_editor();
                    self.status = message;
                    if let Some(id) = self.package.scenes.keys().next().cloned() {
                        self.select_scene(id);
                    } else {
                        self.selected_scene = None;
                        self.selected_stage = None;
                    }
                    info!("apply imported package took {:?}", t0.elapsed());
                }
            }
            ctx.request_repaint();
        }

        while let Ok(ev) = self.dialog_rx.try_recv() {
            match ev {
                DialogResult::Open(path) => match project::package::Package::load_from_path(path) {
                    Ok(pack) => {
                        self.package = pack;
                        self.mark_clean();
                        self.reset_edit_history();
                        self.slal_candidates.clear();
                        self.slal_candidate_idx = 0;
                        self.close_stage_editor();
                        self.status = format!("Opened {}", self.package.pack_path.display());
                        if let Some(id) = self.package.scenes.keys().next().cloned() {
                            self.select_scene(id);
                        } else {
                            self.selected_scene = None;
                            self.selected_stage = None;
                        }
                    }
                    Err(e) => {
                        self.status = format!("Open failed: {e}");
                        error!("{e}");
                    }
                },
                DialogResult::OpenSLALPath(path) => self.start_slal_import(path),
                DialogResult::SaveAs(path) => match self.package.write(path) {
                    Ok(()) => {
                        self.mark_clean();
                        self.status = "Saved".into();
                        self.status_bar_dismissed = false;
                    }
                    Err(e) => {
                        self.status = format!("Save failed: {e}");
                        self.status_bar_dismissed = false;
                        error!("{e}");
                    }
                },
                DialogResult::ExportDir { path, kind } => self.export_dir_chosen(path, kind),
                DialogResult::EnrichFNIS(paths) => self.start_enrich_fnis(paths),
                DialogResult::PickPositionHkx {
                    tab,
                    event_idx,
                    path,
                } => {
                    // Route to the stage editor if it's still open.
                    if let Some(bridge) = &self.stage_editor_bridge {
                        let guard = bridge.lock();
                        if let Ok(mut b) = guard {
                            if let Some(pos) = b.editor.draft.positions.get_mut(tab) {
                                let stem = path
                                    .file_stem()
                                    .map(|s| s.to_string_lossy().to_string())
                                    .unwrap_or_default();
                                if let Some(slot) = pos.event.get_mut(event_idx) {
                                    *slot = stem;
                                } else if event_idx == pos.event.len() {
                                    pos.event.push(stem);
                                }
                            }
                        }
                    }
                    // Remember where this file lives (and its siblings, usually the other actors)
                    // so the preview can find them by name.
                    self.hkx_index.add_file(&path);
                    if let Some(dir) = path.parent() {
                        self.hkx_index.add_dir(
                            dir,
                            false,
                            crate::stage_editor::preview::repaint::repaint_hook(
                                ctx,
                                self.stage_editor_viewport_id.unwrap_or(egui::ViewportId::ROOT),
                            ),
                        );
                    }
                }
                DialogResult::PickSkeleton(path) => {
                    // Route to the Preferences window if it's still open.
                    if let Some(bridge) = &self.prefs_bridge {
                        if let Ok(mut b) = bridge.lock() {
                            b.editor.draft.skeleton_hkx = Some(path.to_string_lossy().into_owned());
                        }
                    }
                    if let Some(vp) = self.prefs_viewport_id {
                        ctx.request_repaint_of(vp);
                    }
                }
                DialogResult::PickSlateDir(path) => {
                    if let Some(bridge) = &self.prefs_bridge {
                        if let Ok(mut b) = bridge.lock() {
                            b.editor.draft.add_slate_dir(path.to_string_lossy().into_owned());
                        }
                    }
                    if let Some(vp) = self.prefs_viewport_id {
                        ctx.request_repaint_of(vp);
                    }
                }
                DialogResult::Cancelled => {}
            }
            ctx.request_repaint();
        }
    }
}

/// Writes one project under `parent/{PackName}`; returns the folder it wrote to.
fn export_pack(
    pack: &project::package::Package,
    parent: &std::path::Path,
    shared_root: Option<&std::path::Path>,
    kind: project::ExportKind,
    opts: &project::ExportOptions,
) -> Result<(PathBuf, project::ExportReport), String> {
    // Shared root if given, else the usual parent/{PackName}.
    let root = match shared_root {
        Some(r) => r.to_path_buf(),
        None => pack.resolve_export_paths(parent, kind).0,
    };
    let report = pack.export_into(&root, kind, opts)?;
    Ok((root, report))
}

fn summarize_missing(missing: &[String]) -> String {
    const SHOWN: usize = 3;
    let head = missing.iter().take(SHOWN).cloned().collect::<Vec<_>>().join(", ");
    if missing.len() > SHOWN {
        format!("{head} and {} more (see log)", missing.len() - SHOWN)
    } else {
        head
    }
}
