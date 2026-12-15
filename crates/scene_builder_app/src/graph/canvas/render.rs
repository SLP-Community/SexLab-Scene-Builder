//! Graph canvas: rendering and input handling.

use std::collections::HashSet;

use egui::{Pos2, Rect, Sense, Stroke, Vec2};
use scene_builder_core::definitions::NanoID;
use scene_builder_core::project::package::scene::Scene;

use super::super::links::add_stage_buttons::{compute_add_stage_buttons, draw_add_stage_buttons};
use super::super::links::edges::{
    arrowhead_handle, compute_edge_path, dist_to_polyline, draw_edge_path,
};
use super::super::nodes::draw::{draw_graph_node, on_node_border};
use super::super::nodes::header_buttons::NodeHeaderButton;
use super::super::nodes::layout::{ensure_graph_node, get_nodes_layout_hashmap};
use super::super::structs::{GraphAction, GraphView, backup_graph_snapshot};
use super::super::toolbar::render::render_graph_toolbar_ui;
use super::background::draw_canvas_bg_mesh_grid;
use crate::config::constants;
use crate::graph::canvas::pencil_cursor::draw_pencil_cursor;
use crate::theme::{colors, sizing};

/// Run the graph canvas UI (grid, edges, nodes, input) and return the resulting action.
pub(crate) fn render_graph_canvas_ui(
    view: &mut GraphView,
    ui: &mut egui::Ui,
    scene: &mut Scene,
) -> GraphAction {
    let mut action = GraphAction::None;
    let mut dirty = false;
    // Node moved by dragging: undoable, but a view change, not an unsaved edit.
    let mut moved = false;
    let mut opened_edge_menu = false;
    let mut opened_node_menu = false;
    let (response, mut painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
    let is_dark = ui.visuals().dark_mode;
    let palette = colors::palette(is_dark);
    let rect = response.rect;
    view.last_canvas_rect = rect;
    painter.rect_filled(rect, 0.0, palette.graph.bg);
    painter.set_clip_rect(rect);

    // Auto-fit on first frame or when requested
    if view.needs_fit {
        if rect.width() >= constants::AUTO_FIT_MIN_W && rect.height() >= constants::AUTO_FIT_MIN_H {
            view.fit_view(rect, scene);
            view.zoom = view.zoom.min(constants::AUTO_FIT_MAX_ZOOM);
            view.needs_fit = false;
        }
    }

    // Draw background grid
    draw_canvas_bg_mesh_grid(&painter, rect, view.pan, view.zoom, is_dark);

    let mut nodes_hashmap = get_nodes_layout_hashmap(scene);

    let hover_pos = response.hover_pos();
    let pointer_pos = response.interact_pointer_pos();

    // Back to front: the stage last selected or dragged goes in front of the rest.
    if let Some(id) = view.selected.clone() {
        view.raised = Some(id);
    }
    let mut z_order: Vec<_> = scene.stages.iter().collect();
    if let Some(i) = view
        .raised
        .as_ref()
        .and_then(|id| z_order.iter().position(|s| &s.id == id))
    {
        let front = z_order.remove(i);
        z_order.push(front);
    }

    // Compute screen-space rectangles for all nodes (for hit testing)
    let node_rects: Vec<(NanoID, Rect)> = z_order
        .iter()
        .filter_map(|s| {
            nodes_hashmap.get(&s.id).map(|p| {
                let tl = view.world_to_screen(rect, *p);
                let br = view.world_to_screen(
                    rect,
                    *p + Vec2::new(sizing::NODE_CARD_W, sizing::NODE_CARD_H),
                );
                (s.id.clone(), Rect::from_min_max(tl, br))
            })
        })
        .collect();

    // Find the topmost node at a screen position (last in draw order = topmost).
    let topmost_node_at = |pos: Pos2| -> Option<NanoID> {
        node_rects
            .iter()
            .rev()
            .find(|(_, r)| r.contains(pos))
            .map(|(id, _)| id.clone())
    };

    // Edge rendering
    let edge_color = palette.graph.edge;
    let bidir_color = palette.graph.bidir_edge;
    let edge_stroke = Stroke::new(
        constants::EDGE_STROKE_BASE
            * view.zoom.clamp(
                constants::EDGE_STROKE_ZOOM_MIN,
                constants::EDGE_STROKE_ZOOM_MAX,
            ),
        edge_color,
    );
    let bidir_stroke = Stroke::new(
        constants::BIDIR_EDGE_STROKE_BASE
            * view.zoom.clamp(
                constants::EDGE_STROKE_ZOOM_MIN,
                constants::EDGE_STROKE_ZOOM_MAX,
            ),
        bidir_color,
    );
    let mut edge_paths: Vec<(NanoID, NanoID, Vec<Pos2>)> = Vec::new();
    // World-space card rects: links are routed around every node other than their own two.
    let world_rects: Vec<(NanoID, Rect)> = nodes_hashmap
        .iter()
        .map(|(nid, p)| {
            (
                nid.clone(),
                Rect::from_min_size(*p, Vec2::new(sizing::NODE_CARD_W, sizing::NODE_CARD_H)),
            )
        })
        .collect();

    for (id, node) in &scene.graph {
        let Some(from) = nodes_hashmap.get(id).copied() else {
            continue;
        };
        let sibling_count = node.dest.len();
        for (sib_idx, dest) in node.dest.iter().enumerate() {
            let Some(to) = nodes_hashmap.get(dest).copied() else {
                continue;
            };
            let is_bidir = scene
                .graph
                .get(dest)
                .is_some_and(|back| back.dest.iter().any(|d| d == id));
            // The link whose arrowhead is being dragged is shown as a rubber band instead.
            if view.reconnect_drag.as_ref() == Some(&(id.clone(), dest.clone())) {
                continue;
            }
            let is_selected_edge = view.selected_edge.as_ref() == Some(&(id.clone(), dest.clone()));
            let stroke = if is_selected_edge {
                Stroke::new(edge_stroke.width * 1.5, palette.accent)
            } else if is_bidir {
                bidir_stroke
            } else {
                edge_stroke
            };
            let fan_offset = if sibling_count > 1 {
                let spacing = (sizing::EDGE_FAN_BASE_SPACING / (sibling_count as f32).sqrt())
                    .max(sizing::EDGE_FAN_MIN_SPACING);
                (sib_idx as f32 - (sibling_count as f32 - 1.0) * 0.5) * spacing
            } else {
                0.0
            };
            let obstacles: Vec<Rect> = world_rects
                .iter()
                .filter(|(nid, _)| nid != id && nid != dest)
                .map(|(_, r)| *r)
                .collect();
            let path = compute_edge_path(
                |r, p| view.world_to_screen(r, p),
                rect,
                from,
                to,
                fan_offset,
                &obstacles,
            );
            draw_edge_path(&painter, &path, stroke, view.zoom);
            edge_paths.push((id.clone(), dest.clone(), path));
        }
    }

    // Link being drawn: only the node it ends on matters, so just light that node up.
    if let (Some(from_id), Some(pointer)) = (&view.connect_drag, hover_pos) {
        if let Some(target) = topmost_node_at(pointer) {
            if &target != from_id {
                if let Some((_, r)) = node_rects.iter().find(|(id, _)| *id == target) {
                    painter.rect_stroke(
                        r.expand(3.0),
                        6.0 * view.zoom.clamp(0.5, 1.5),
                        Stroke::new(2.0, palette.accent),
                        egui::StrokeKind::Outside,
                    );
                }
            }
        }
    }

    // Draw arrowhead-drag rubber band (the link follows the pointer; the target node lights up).
    if let (Some((from_id, _)), Some(pointer)) = (&view.reconnect_drag, hover_pos) {
        if let Some(from) = nodes_hashmap.get(from_id).copied() {
            let pointer_world = view.screen_to_world(rect, pointer);
            let (start_world, _) = super::super::links::edges::best_port(from, pointer_world);
            let start = view.world_to_screen(rect, start_world);
            let band = Stroke::new(edge_stroke.width * 1.5, palette.accent);
            draw_edge_path(&painter, &[start, pointer], band, view.zoom);
            if let Some(target) = topmost_node_at(pointer) {
                if &target != from_id {
                    if let Some((_, r)) = node_rects.iter().find(|(id, _)| *id == target) {
                        painter.rect_stroke(
                            r.expand(3.0),
                            6.0 * view.zoom.clamp(0.5, 1.5),
                            Stroke::new(2.0, palette.accent),
                            egui::StrokeKind::Outside,
                        );
                    }
                }
            }
        }
    }

    // Right-click: a node opens the node menu, a link the link menu; elsewhere closes them.
    if response.secondary_clicked() {
        view.edge_menu = None;
        view.node_menu = None;
        if let Some(pos) = pointer_pos {
            if !view.locked {
                if let Some(id) = topmost_node_at(pos) {
                    view.node_menu = Some((id, pos));
                    opened_node_menu = true;
                }
            }
            if !view.locked && topmost_node_at(pos).is_none() {
                let hit = edge_paths
                    .iter()
                    .find(|(_, _, path)| dist_to_polyline(pos, path) <= constants::EDGE_HIT_DIST)
                    .map(|(a, b, _)| (a.clone(), b.clone()));
                if let Some(edge) = hit {
                    view.edge_menu = Some((edge, pos));
                    opened_edge_menu = true;
                }
            }
        }
    }

    let mut clicked: Option<NanoID> = None;
    let mut double: Option<NanoID> = None;
    let mut button_hit: Option<(NanoID, NodeHeaderButton)> = None;
    // The "+" Insert Stage buttons sit mid-link, so they take priority over the link's own handling.
    let add_buttons = if view.locked {
        Vec::new()
    } else {
        compute_add_stage_buttons(view.zoom, rect, &edge_paths)
    };
    // A "+" covered by a node is hidden behind it, so it can't be hit either.
    let hovered_add = hover_pos
        .filter(|p| topmost_node_at(*p).is_none())
        .and_then(|p| add_buttons.iter().position(|b| b.contains(p)));
    let mut add_action: Option<GraphAction> = None;
    if let Some(i) = hovered_add {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        if response.clicked() {
            add_action = Some(add_buttons[i].action.clone());
        }
    }
    // Arrowheads are grab handles: click selects the link, drag re-routes its destination.
    let hovered_arrow = if hovered_add.is_some() || view.locked {
        None
    } else {
        hover_pos.and_then(|p| {
            edge_paths.iter().position(|(_, _, path)| {
                arrowhead_handle(path, view.zoom).is_some_and(|(c, r)| c.distance(p) <= r)
            })
        })
    };
    let mut clicked_edge: Option<(NanoID, NanoID)> = None;
    if let Some(i) = hovered_arrow {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        if response.clicked() {
            clicked_edge = Some((edge_paths[i].0.clone(), edge_paths[i].1.clone()));
        }
    }
    if view.reconnect_drag.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    }
    let mut hover_button = hovered_add.is_some() || hovered_arrow.is_some();
    // Pointer over a node's link-grab band: show it, so the drag-to-link zone is discoverable.
    let hovered_port: Option<NanoID> = if hover_button
        || view.locked
        || view.reconnect_drag.is_some()
        || view.dragging_node.is_some()
        || view.pending_node.is_some()
        || view.panning_bg
    {
        None
    } else {
        hover_pos.and_then(|p| {
            // A node covered by another at this point has no grab band there.
            let front = topmost_node_at(p);
            scene.stages.iter().rev().find_map(|s| {
                if front.as_ref().is_some_and(|f| *f != s.id) {
                    return None;
                }
                let pos = nodes_hashmap.get(&s.id)?;
                on_node_border(rect, *pos, p, |r, w| view.world_to_screen(r, w), view.zoom)
                    .then(|| s.id.clone())
            })
        })
    };
    let pencil_at = if view.connect_drag.is_some() {
        hover_pos.or(pointer_pos)
    } else if hovered_port.is_some() {
        hover_pos
    } else {
        None
    };
    if pencil_at.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::None);
    }

    // Drawn with the links, beneath the nodes.
    draw_add_stage_buttons(ui, &painter, &palette, &add_buttons, hovered_add);
    // Stages that are one of several paths out of another stage need navigation text.
    let branch_targets: HashSet<&NanoID> = scene
        .graph
        .values()
        .filter(|n| n.dest.len() > 1)
        .flat_map(|n| &n.dest)
        .collect();

    for stage in z_order {
        let Some(pos) = nodes_hashmap.get(&stage.id).copied() else {
            continue;
        };
        let node_rect = {
            let tl = view.world_to_screen(rect, pos);
            let br = view.world_to_screen(
                rect,
                pos + Vec2::new(sizing::NODE_CARD_W, sizing::NODE_CARD_H),
            );
            Rect::from_min_max(tl, br)
        };
        // Skip nodes that are way off-screen (with some margin for edges/selection)
        if !rect.intersects(node_rect.expand(constants::NODE_CULL_MARGIN * view.zoom)) {
            continue;
        }

        let is_root = scene.root == stage.id;
        let is_sink = scene.graph.get(&stage.id).map(|n| n.dest.is_empty()).unwrap_or(true);
        let is_branch_target = branch_targets.contains(&stage.id);
        let hovered = hover_pos.map(|p| node_rect.contains(p)).unwrap_or(false);

        let buttons = draw_graph_node(
            ui,
            &painter,
            &palette,
            stage,
            node_rect,
            is_root,
            is_sink,
            is_branch_target,
            hovered,
            view.selected.as_ref() == Some(&stage.id),
            view.connect_drag.as_ref() == Some(&stage.id),
            view.unedited.contains(&stage.id),
            view.zoom,
        );

        // Check for button hovers/clicks
        if hovered {
            if let Some(p) = hover_pos {
                for (r, b) in &buttons {
                    if r.contains(p) {
                        hover_button = true;
                        if response.clicked() {
                            button_hit = Some((stage.id.clone(), *b));
                        }
                    }
                }
            }
        }

        // Check for node click/double-click
        if let Some(p) = pointer_pos {
            if node_rect.contains(p) && button_hit.is_none() && !hover_button {
                if response.double_clicked() {
                    double = Some(stage.id.clone());
                } else if response.clicked() {
                    clicked = Some(stage.id.clone());
                }
            }
        }
    }

    if let Some(id) = view.connect_drag.as_ref().or(hovered_port.as_ref()) {
        if let Some((_, r)) = node_rects.iter().find(|(nid, _)| nid == id) {
            painter.rect_stroke(
                r.expand(4.0),
                6.0 * view.zoom.clamp(0.5, 1.5),
                Stroke::new(3.0, palette.accent.gamma_multiply(0.4)),
                egui::StrokeKind::Outside,
            );
        }
    }
    for (i, (from, to, path)) in edge_paths.iter().enumerate() {
        let is_sel = view.selected_edge.as_ref() == Some(&(from.clone(), to.clone()));
        if !is_sel && hovered_arrow != Some(i) {
            continue;
        }
        if let Some((center, radius)) = arrowhead_handle(path, view.zoom) {
            painter.circle_stroke(center, radius, Stroke::new(1.5, palette.accent));
        }
    }

    // Freehand pencil stroke while linking: drawn on top, replaced by the routed link on drop.
    if view.connect_trail.len() >= 2 {
        painter.add(egui::Shape::line(
            view.connect_trail.clone(),
            Stroke::new(edge_stroke.width * 1.5, palette.accent),
        ));
    }
    if let Some(tip) = pencil_at {
        draw_pencil_cursor(&painter, tip);
    }

    // Empty scene: nothing to hang a "+" on, so offer a single centred button.
    if scene.stages.is_empty() {
        let btn_rect = Rect::from_center_size(rect.center(), Vec2::new(140.0, 34.0));
        if ui.put(btn_rect, egui::Button::new("+  Add Stage")).clicked() {
            add_action = Some(GraphAction::AddStage);
        }
    }

    if response.drag_started_by(egui::PointerButton::Primary) {
        if let Some(p) = pointer_pos {
            // egui reports the drag a few px after the press, so hit-test at the press point.
            let press = ui.input(|i| i.pointer.press_origin()).unwrap_or(p);
            let arrow_hit = if view.locked
                || (topmost_node_at(press).is_none()
                    && add_buttons.iter().any(|b| b.contains(press)))
            {
                None
            } else {
                edge_paths.iter().position(|(_, _, path)| {
                    arrowhead_handle(path, view.zoom).is_some_and(|(c, r)| c.distance(press) <= r)
                })
            };
            let port_hit = if view.locked || hover_button || arrow_hit.is_some() {
                None
            } else {
                let front = topmost_node_at(press);
                scene.stages.iter().rev().find_map(|s| {
                    if front.as_ref().is_some_and(|f| *f != s.id) {
                        return None;
                    }
                    let pos = nodes_hashmap.get(&s.id)?;
                    on_node_border(
                        rect,
                        *pos,
                        press,
                        |r, w| view.world_to_screen(r, w),
                        view.zoom,
                    )
                    .then(|| s.id.clone())
                })
            };
            if let Some(i) = arrow_hit {
                let edge = (edge_paths[i].0.clone(), edge_paths[i].1.clone());
                view.reconnect_drag = Some(edge.clone());
                view.selected_edge = Some(edge);
                view.selected = None;
                view.pending_node = None;
                view.panning_bg = false;
            } else if let Some(id) = port_hit {
                view.connect_drag = Some(id);
                view.connect_trail.clear();
                view.connect_trail.push(press);
                view.pending_node = None;
                view.panning_bg = false;
            } else if hover_button {
                view.pending_node = None;
                view.panning_bg = false;
            } else if let Some(id) = topmost_node_at(p) {
                if !view.locked {
                    view.pending_node = Some(id.clone());
                    view.drag_accum = Vec2::ZERO;
                    view.drag_snapshot = Some(backup_graph_snapshot(scene));
                }
                view.selected = Some(id);
                view.selected_edge = None;
                view.panning_bg = false;
            } else {
                view.panning_bg = true;
                view.pending_node = None;
                view.dragging_node = None;
            }
        }
    }

    // Middle-drag pans everywhere; right-drag pans only on the background.
    if response.drag_started_by(egui::PointerButton::Middle) {
        view.panning_bg = true;
        view.pending_node = None;
    }
    if response.drag_started_by(egui::PointerButton::Secondary) {
        let over_node = pointer_pos.and_then(|p| topmost_node_at(p)).is_some();
        if !over_node {
            view.panning_bg = true;
            view.pending_node = None;
        }
    }

    let primary_drag = response.dragged_by(egui::PointerButton::Primary);
    let mid_right_drag = response.dragged_by(egui::PointerButton::Middle)
        || response.dragged_by(egui::PointerButton::Secondary);

    if primary_drag || mid_right_drag {
        ui.ctx().request_repaint();
        let delta = response.drag_delta();

        if view.connect_drag.is_some() || view.reconnect_drag.is_some() {
            // Connect / arrowhead drag — just track, drawing happens at top of next frame
            if view.connect_drag.is_some() {
                if let Some(p) = pointer_pos {
                    if view.connect_trail.last().map_or(true, |l| l.distance(p) >= 2.0) {
                        view.connect_trail.push(p);
                    }
                }
            }
        } else if view.panning_bg || mid_right_drag {
            view.pan += delta / view.zoom;
        } else if let Some(id) = view.pending_node.clone() {
            view.drag_accum += delta;
            if view.drag_accum.length() >= constants::DRAG_THRESHOLD {
                view.dragging_node = Some(id);
                view.pending_node = None;
                let world_delta = view.drag_accum / view.zoom;
                if let Some(node) = scene.graph.get_mut(view.dragging_node.as_ref().unwrap()) {
                    node.x += world_delta.x;
                    node.y += world_delta.y;
                    moved = true;
                }
                view.drag_accum = Vec2::ZERO;
            }
        } else if let Some(id) = view.dragging_node.clone() {
            if primary_drag {
                let world_delta = delta / view.zoom;
                if let Some(pos) = nodes_hashmap.get_mut(&id) {
                    *pos += world_delta;
                }
                if let Some(node) = scene.graph.get_mut(&id) {
                    node.x += world_delta.x;
                    node.y += world_delta.y;
                    moved = true;
                } else if let Some(pos) = nodes_hashmap.get(&id).copied() {
                    ensure_graph_node(scene, &id, 0);
                    if let Some(node) = scene.graph.get_mut(&id) {
                        node.x = pos.x;
                        node.y = pos.y;
                        moved = true;
                    }
                }
            }
        }
    }

    if response.drag_stopped() {
        // Complete connect-drag: create edge
        if let Some(from) = view.connect_drag.take() {
            if let Some(p) = hover_pos.or(pointer_pos) {
                if let Some(target) = topmost_node_at(p) {
                    if target != from {
                        view.push_undo(scene);
                        ensure_graph_node(scene, &from, 0);
                        if let Some(node) = scene.graph.get_mut(&from) {
                            if !node.dest.iter().any(|d| d == &target) {
                                node.dest.push(target.clone());
                                dirty = true;
                            }
                        }
                        ensure_graph_node(scene, &target, 0);
                    }
                }
            }
        }
        // Dropping on empty canvas, the source, or an already-linked node cancels the re-route.
        if let Some((from, old_dest)) = view.reconnect_drag.take() {
            if let Some(target) = hover_pos.or(pointer_pos).and_then(|p| topmost_node_at(p)) {
                let slot = scene.graph.get(&from).and_then(|n| {
                    let valid = target != from && !n.dest.iter().any(|d| d == &target);
                    valid.then(|| n.dest.iter().position(|d| d == &old_dest)).flatten()
                });
                if let Some(i) = slot {
                    view.push_undo(scene);
                    if let Some(node) = scene.graph.get_mut(&from) {
                        node.dest[i] = target.clone();
                    }
                    ensure_graph_node(scene, &target, 0);
                    view.selected_edge = Some((from, target));
                    dirty = true;
                }
            }
        }
        // Record undo snapshot if anything changed (position or links)
        if dirty || moved {
            if let Some(snap) = view.drag_snapshot.take() {
                view.undo_stack.push(snap);
                view.redo_stack.clear();
            }
        }
        // Reset all drag state
        view.connect_trail.clear();
        view.dragging_node = None;
        view.pending_node = None;
        view.panning_bg = false;
        view.drag_accum = Vec2::ZERO;
        view.drag_snapshot = None;
    }

    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.0 {
            let factor = (scroll * constants::SCROLL_ZOOM_SENSITIVITY).exp();
            if let Some(pointer) = hover_pos {
                view.zoom_at(rect, pointer, factor);
            } else {
                view.zoom_by(factor);
            }
            ui.ctx().request_repaint();
        }
    }

    if let Some((id, pos)) = view.node_menu.clone() {
        if scene.stages.iter().any(|s| s.id == id) {
            let is_root = scene.root == id;
            let is_sink = scene.graph.get(&id).map(|n| n.dest.is_empty()).unwrap_or(true);
            let has_links = !is_sink || scene.graph.values().any(|n| n.dest.contains(&id));
            let items = [
                (NodeHeaderButton::Edit, "Edit", true, false),
                (
                    NodeHeaderButton::Clone,
                    if is_sink { "Add stage" } else { "Add branch" },
                    true,
                    false,
                ),
                (NodeHeaderButton::CloneTo, "Clone to…", true, false),
                (NodeHeaderButton::Root, "Mark as root", !is_root, false),
                (
                    NodeHeaderButton::Unlink,
                    "Remove connections",
                    has_links,
                    false,
                ),
                (NodeHeaderButton::Delete, "Delete", true, true),
            ];
            let labels: Vec<&str> = items.iter().map(|(_, label, ..)| *label).collect();
            let mut picked: Option<NodeHeaderButton> = None;
            let popup = egui::Area::new(egui::Id::unique("graph_node_ctx"))
                .order(egui::Order::Foreground)
                .fixed_pos(pos)
                .constrain(true)
                .show(ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_width(menu_width(ui, &labels));
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                            for (btn, label, enabled, danger) in items {
                                let mut text = egui::RichText::new(label);
                                if danger {
                                    text = text.color(colors::BTN_DANGER);
                                }
                                if ui
                                    .add_enabled_ui(enabled, |ui| ui.selectable_label(false, text))
                                    .inner
                                    .clicked()
                                {
                                    picked = Some(btn);
                                }
                            }
                        });
                    });
                });
            if let Some(btn) = picked {
                button_hit = Some((id, btn));
            }
            // The RMB that opened the menu is "elsewhere" on this frame.
            if picked.is_some() || (popup.response.clicked_elsewhere() && !opened_node_menu) {
                view.node_menu = None;
            }
        } else {
            view.node_menu = None;
        }
    }

    if let Some(edge) = clicked_edge {
        view.selected_edge = Some(edge);
        view.selected = None;
    } else if response.clicked() {
        view.selected_edge = None;
    }
    if let Some(add) = add_action {
        action = add;
    } else if let Some((id, btn)) = button_hit {
        view.selected = Some(id.clone());
        action = match btn {
            NodeHeaderButton::Edit => GraphAction::OpenEditor(id),
            NodeHeaderButton::Clone => GraphAction::CloneStage(id),
            NodeHeaderButton::CloneTo => GraphAction::CloneStageTo(id),
            NodeHeaderButton::Root => GraphAction::SetRoot(id),
            NodeHeaderButton::Unlink => {
                view.push_undo(scene);
                if let Some(node) = scene.graph.get_mut(&id) {
                    node.dest.clear();
                }
                for node in scene.graph.values_mut() {
                    node.dest.retain(|d| d != &id);
                }
                view.selected_edge = None;
                dirty = true;
                GraphAction::None
            }
            NodeHeaderButton::Delete => GraphAction::DeleteStage(id),
        };
    } else if let Some(id) = double {
        view.selected = Some(id.clone());
        action = GraphAction::OpenEditor(id);
    } else if let Some(id) = clicked {
        view.selected = Some(id.clone());
        action = GraphAction::Select(id);
    } else if response.clicked()
        && view.dragging_node.is_none()
        && view.pending_node.is_none()
        && !view.panning_bg
        && !hover_button
    {
        if let Some(pos) = pointer_pos {
            if topmost_node_at(pos).is_none() {
                view.selected = None;
            }
        }
    }

    if let Some(((from, to), pos)) = view.edge_menu.clone() {
        let exists = scene
            .graph
            .get(&from)
            .is_some_and(|n| n.dest.iter().any(|d| d == &to));
        // A two-way link cannot be reversed without duplicating it, so it can only be broken.
        let can_reverse = exists
            && !scene
                .graph
                .get(&to)
                .is_some_and(|n| n.dest.iter().any(|d| d == &from));
        let mut reverse = false;
        let mut break_link = false;
        let popup = egui::Area::new(egui::Id::unique("graph_link_ctx"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .constrain(true)
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(menu_width(ui, &["Reverse link", "Break link"]));
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                        if ui
                            .add_enabled_ui(can_reverse, |ui| {
                                ui.selectable_label(false, "Reverse link")
                            })
                            .inner
                            .clicked()
                        {
                            reverse = true;
                        }
                        if ui
                            .add_enabled_ui(exists, |ui| {
                                ui.selectable_label(
                                    false,
                                    egui::RichText::new("Break link").color(colors::BTN_DANGER),
                                )
                            })
                            .inner
                            .clicked()
                        {
                            break_link = true;
                        }
                    });
                });
            });
        if reverse {
            view.push_undo(scene);
            if let Some(node) = scene.graph.get_mut(&from) {
                node.dest.retain(|d| d != &to);
            }
            ensure_graph_node(scene, &to, 0);
            if let Some(node) = scene.graph.get_mut(&to) {
                node.dest.push(from.clone());
            }
            if view.selected_edge.as_ref() == Some(&(from.clone(), to.clone())) {
                view.selected_edge = Some((to.clone(), from.clone()));
            }
            // The start stage lost its only entry: whatever now leads only out of `to` becomes the new start.
            if scene.root == from && !scene.graph.values().any(|n| n.dest.contains(&to)) {
                scene.root = to.clone();
            }
            dirty = true;
        }
        if break_link {
            view.push_undo(scene);
            if let Some(node) = scene.graph.get_mut(&from) {
                node.dest.retain(|d| d != &to);
            }
            if view.selected_edge.as_ref() == Some(&(from.clone(), to.clone())) {
                view.selected_edge = None;
            }
            dirty = true;
        }
        // The RMB that opened the menu is "elsewhere" on this frame.
        if reverse || break_link || (popup.response.clicked_elsewhere() && !opened_edge_menu) {
            view.edge_menu = None;
        }
    }

    // Mark dirty if graph was modified but no stronger action was generated
    if dirty {
        match action {
            GraphAction::OpenEditor(_)
            | GraphAction::SetRoot(_)
            | GraphAction::DeleteStage(_)
            | GraphAction::CloneStage(_)
            | GraphAction::CloneStageTo(_)
            | GraphAction::ClearCanvas
            | GraphAction::AddStage
            | GraphAction::InsertStage { .. }
            | GraphAction::Arrange => {}
            _ => action = GraphAction::Dirty,
        }
    }

    let dock_action = render_graph_toolbar_ui(view, ui, scene, rect);
    if matches!(action, GraphAction::None) {
        action = dock_action;
    }

    action
}

/// Width that fits the widest of `labels` as selectable-label rows in a context menu.
fn menu_width(ui: &egui::Ui, labels: &[&str]) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let text_w = labels
        .iter()
        .map(|t| {
            ui.painter()
                .layout_no_wrap((*t).to_string(), font.clone(), egui::Color32::BLACK)
                .size()
                .x
        })
        .fold(0.0, f32::max);
    text_w + 2.0 * ui.spacing().button_padding.x + 2.0
}
