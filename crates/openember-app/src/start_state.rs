//! The start state: the card the viewport shows before a project is opened.
//!
//! It is the first thing a new user sees: a title, a button for the Project
//! manager, a button for a new project and the three newest projects by name.
//! One click, or the close cross, puts it away for the session.

use egui::{Area, Order, Rect, RichText, Stroke};
use openember_library::Recents;
use openember_ui::theme;

use crate::project_manager::Action;

/// Draws the card. `open` is true while the card is up; the cross and every
/// button set it to false, which puts the card away.
pub(crate) fn card(
    ui: &mut egui::Ui,
    viewport: Rect,
    recents: &Recents,
    manager_open: &mut bool,
    open: &mut bool,
) -> Option<Action> {
    let mut action = None;
    let at = egui::pos2(viewport.center().x - 165.0, viewport.top() + 64.0);
    let area = Area::new(egui::Id::unique("openember_start_state"))
        .order(Order::Foreground)
        .fixed_pos(at)
        .constrain_to(viewport);
    area.show(ui.ctx(), |ui| {
        egui::Frame::new()
            .fill(theme::overlay())
            .stroke(Stroke::new(1.0, theme::line()))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                // A fixed width: the cross is laid out from the right edge, so
                // a minimum alone lets the row grow the card.
                ui.set_width(330.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("OpenEmber").size(theme::FONT_LABEL));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if openember_ui::icons::small_icon_button(
                            ui,
                            "x",
                            12.0,
                            theme::muted(),
                            "put the card away",
                        )
                        .clicked()
                        {
                            *open = false;
                        }
                    });
                });
                ui.label(
                    RichText::new("Live smoke and fire, in a node graph.")
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Project manager").clicked() {
                        *manager_open = true;
                        *open = false;
                    }
                    if ui.button("New project").clicked() {
                        action = Some(Action::NewProject);
                        *open = false;
                    }
                });
                let recent: Vec<&openember_library::RecentItem> =
                    recents.of_kind("project").into_iter().take(3).collect();
                if !recent.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Recent projects")
                            .size(theme::FONT_SMALL)
                            .color(theme::muted()),
                    );
                    for item in recent {
                        if ui
                            .add(egui::Button::new(
                                RichText::new(&item.title).size(theme::FONT_SMALL),
                            ))
                            .clicked()
                        {
                            action = Some(Action::OpenProject(item.path.clone()));
                            *open = false;
                        }
                    }
                }
            });
    });
    action
}

#[cfg(test)]
mod tests {
    use egui::{Event, Modifiers, PointerButton, Pos2, Rect, pos2, vec2};
    use openember_library::Recents;

    use super::card;
    use crate::project_manager::Action;

    /// What one click on the card did.
    struct Clicked {
        open: bool,
        manager_open: bool,
        action: Option<Action>,
    }

    /// Shows the card, then moves, presses and releases the pointer at `spot`,
    /// measured from the card's own rect.
    fn click(spot: impl Fn(Rect) -> Pos2) -> Clicked {
        let ctx = egui::Context::default();
        let viewport = Rect::from_min_size(Pos2::ZERO, vec2(1200.0, 800.0));
        let recents = Recents::default();
        let mut result = Clicked {
            open: true,
            manager_open: false,
            action: None,
        };
        let mut at = Pos2::ZERO;
        for step in 0..6 {
            let button = |pressed| Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            let events = match step {
                3 => vec![Event::PointerMoved(at)],
                4 => vec![button(true)],
                5 => vec![button(false)],
                _ => Vec::new(),
            };
            let input = egui::RawInput {
                screen_rect: Some(viewport),
                time: Some(f64::from(step) / 60.0),
                events,
                ..Default::default()
            };
            let mut full = ctx.run_ui(input, |ui| {
                if result.open {
                    let asked = card(
                        ui,
                        viewport,
                        &recents,
                        &mut result.manager_open,
                        &mut result.open,
                    );
                    result.action = result.action.take().or(asked);
                }
            });
            // Nothing paints here, so the font texture is dropped on purpose.
            full.textures_delta.clear();
            let rect = ctx
                .memory(|memory| memory.area_rect(egui::Id::unique("openember_start_state")))
                .expect("the card has a rect");
            assert!(rect.width() < 360.0, "the card grew to {rect:?}");
            at = spot(rect);
        }
        result
    }

    #[test]
    fn the_card_stays_up_without_a_click_on_a_button() {
        let result = click(|rect| rect.left_top() + vec2(30.0, 34.0));
        assert!(result.open);
        assert!(result.action.is_none());
    }

    #[test]
    fn the_cross_puts_the_card_away() {
        let result = click(|rect| pos2(rect.right() - 19.0, rect.top() + 19.0));
        assert!(!result.open);
        assert!(!result.manager_open);
        assert!(result.action.is_none());
    }

    #[test]
    fn the_buttons_put_the_card_away_and_do_their_work() {
        let manager = click(|rect| pos2(rect.left() + 40.0, rect.bottom() - 20.0));
        assert!(!manager.open);
        assert!(manager.manager_open);
        let new = click(|rect| pos2(rect.left() + 150.0, rect.bottom() - 20.0));
        assert!(!new.open);
        assert!(matches!(new.action, Some(Action::NewProject)));
    }
}
