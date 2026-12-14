//! Bottom-left toast notifications.

use crate::config::constants;
use crate::theme::colors;
use crate::theme::sizing;
use egui::{Color32, RichText};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Warning,
}

impl ToastKind {
    fn glyph(self) -> &'static str {
        match self {
            ToastKind::Success => "✔",
            ToastKind::Error => "✖",
            ToastKind::Warning => "⚠",
        }
    }

    fn color(self) -> Color32 {
        match self {
            ToastKind::Success => colors::STATUS_GREEN,
            ToastKind::Error => colors::STATUS_RED,
            ToastKind::Warning => colors::STATUS_YELLOW,
        }
    }
}

#[derive(Debug, Clone)]
struct Toast {
    kind: ToastKind,
    title: String,
    description: String,
    expires_at: f64,
}

#[derive(Debug, Default)]
pub struct Toasts {
    items: Vec<Toast>,
}

impl Toasts {
    pub fn push(&mut self, ctx: &egui::Context, kind: ToastKind, title: &str, description: &str) {
        let now = ctx.input(|i| i.time);
        let ttl = match kind {
            ToastKind::Error => constants::TOAST_ERROR_TTL,
            _ => constants::TOAST_DEFAULT_TTL,
        };
        self.items.push(Toast {
            kind,
            title: title.to_string(),
            description: description.to_string(),
            expires_at: now + ttl,
        });
    }

    pub fn ui(&mut self, ctx: &egui::Context) {
        if self.items.is_empty() {
            return;
        }
        let now = ctx.input(|i| i.time);
        self.items.retain(|t| t.expires_at > now);
        if self.items.is_empty() {
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(
            constants::TOAST_REPAINT_MS,
        ));

        let mut dismiss: Option<usize> = None;
        egui::Area::new(egui::Id::unique("toast_stack"))
            .anchor(egui::Align2::LEFT_BOTTOM, sizing::TOAST_ANCHOR)
            .order(egui::Order::Foreground)
            .interactable(true)
            .show(ctx, |ui| {
                for (i, toast) in self.items.iter().enumerate() {
                    egui::Frame::popup(ui.style())
                        .inner_margin(egui::Margin::same(sizing::TOAST_INNER_MARGIN))
                        .show(ui, |ui| {
                            ui.set_max_width(sizing::TOAST_MAX_W);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(toast.kind.glyph())
                                        .color(toast.kind.color())
                                        .size(sizing::TOAST_GLYPH_SIZE),
                                );
                                ui.label(RichText::new(&toast.title).strong());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("✕").clicked() {
                                            dismiss = Some(i);
                                        }
                                    },
                                );
                            });
                            if !toast.description.is_empty() {
                                ui.label(&toast.description);
                            }
                        });
                }
            });
        if let Some(i) = dismiss {
            self.items.remove(i);
        }
    }
}
