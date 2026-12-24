//! Neutral launcher view with recent-document branching.

use app_core::{Action, DocumentKindRegistry, action::ids};
use egui::{RichText, ScrollArea, Ui};

use crate::theme::ThemeTokens;

/// Recent-document presentation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RecentViewMode {
    /// Vertical list.
    #[default]
    List,
    /// Tile grid.
    Tile,
}

/// One recent document row/tile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentDocument {
    /// Display title.
    pub title: String,
    /// Relative timestamp or subtitle.
    pub subtitle: String,
    /// Kind id string.
    pub kind: String,
}

/// Template card under a document-kind row. The first card is always `빈 문서`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateCard {
    /// Template id (`blank`, host ids, …).
    pub id: String,
    /// Card label.
    pub label: String,
}

/// Launcher data owned by the shell chrome.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LauncherModel {
    /// Recent documents. Empty triggers the full-width create layout.
    pub recent: Vec<RecentDocument>,
    /// Extra templates keyed by document-kind id. `빈 문서` is prepended at draw time.
    pub templates: Vec<(String, Vec<TemplateCard>)>,
    /// List vs tile for the recent column.
    pub recent_view: RecentViewMode,
}

/// Layout branch derived from `recent.is_empty()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LauncherLayout {
    /// Full-width "새 문서 만들기".
    FullWidthCreate,
    /// ~55% recent / ~45% create.
    Split {
        /// Recent column fraction.
        recent: f32,
        /// Create column fraction.
        create: f32,
    },
}

/// Branch the launcher layout from the recent list.
pub fn launcher_layout(recent_is_empty: bool) -> LauncherLayout {
    if recent_is_empty {
        LauncherLayout::FullWidthCreate
    } else {
        LauncherLayout::Split {
            recent: 0.55,
            create: 0.45,
        }
    }
}

/// Cards for a kind, always starting with `빈 문서`.
pub fn cards_for_kind(model: &LauncherModel, kind_id: &str) -> Vec<TemplateCard> {
    let mut cards = vec![TemplateCard {
        id: "blank".into(),
        label: "빈 문서".into(),
    }];
    if let Some((_, extra)) = model.templates.iter().find(|(id, _)| id == kind_id) {
        cards.extend(extra.iter().cloned());
    }
    cards
}

/// Draw the launcher. Emits [`ids::DOC_CREATE`] with the kind id as text payload.
pub fn launcher_ui(
    ui: &mut Ui,
    model: &mut LauncherModel,
    kinds: &DocumentKindRegistry,
    tokens: &ThemeTokens,
    actions: &mut Vec<Action>,
) {
    ui.visuals_mut().override_text_color = Some(tokens.text);
    match launcher_layout(model.recent.is_empty()) {
        LauncherLayout::FullWidthCreate => {
            ui.heading("새 문서 만들기");
            ui.add_space(12.0);
            create_area(ui, model, kinds, actions);
        }
        LauncherLayout::Split { recent, create } => {
            ui.columns(2, |columns| {
                columns[0].set_width(columns[0].available_width() * (recent / (recent + create)));
                recent_area(&mut columns[0], model);
                columns[1].heading("혹시 새 문서 시작");
                create_area(&mut columns[1], model, kinds, actions);
            });
        }
    }
}

fn recent_area(ui: &mut Ui, model: &mut LauncherModel) {
    ui.horizontal(|ui| {
        ui.heading("최근 문서");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .selectable_label(model.recent_view == RecentViewMode::Tile, "▦ 타일")
                .clicked()
            {
                model.recent_view = RecentViewMode::Tile;
            }
            if ui
                .selectable_label(model.recent_view == RecentViewMode::List, "≡ 리스트")
                .clicked()
            {
                model.recent_view = RecentViewMode::List;
            }
        });
    });
    ui.separator();
    match model.recent_view {
        RecentViewMode::List => {
            for doc in &model.recent {
                ui.horizontal(|ui| {
                    ui.label(&doc.title);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(&doc.subtitle).weak());
                    });
                });
            }
        }
        RecentViewMode::Tile => {
            ui.horizontal_wrapped(|ui| {
                for doc in &model.recent {
                    ui.group(|ui| {
                        ui.label(&doc.title);
                        ui.label(RichText::new(&doc.subtitle).weak());
                    });
                }
            });
        }
    }
}

fn create_area(
    ui: &mut Ui,
    model: &LauncherModel,
    kinds: &DocumentKindRegistry,
    actions: &mut Vec<Action>,
) {
    for kind in kinds.iter() {
        ui.label(RichText::new(&kind.label).strong());
        if !kind.description.is_empty() {
            ui.label(RichText::new(&kind.description).weak());
        }
        ScrollArea::horizontal()
            .id_salt(kind.id.as_str())
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for card in cards_for_kind(model, kind.id.as_str()) {
                        let response = ui.add_sized([112.0, 80.0], egui::Button::new(&card.label));
                        if response.clicked() {
                            actions.push(Action::with_value(
                                ids::DOC_CREATE,
                                app_core::ActionValue::Text(kind.id.as_str().to_owned()),
                            ));
                        }
                    }
                });
            });
        ui.add_space(8.0);
    }
}
