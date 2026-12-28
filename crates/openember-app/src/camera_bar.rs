//! The view buttons and the auto-orbit toggle in the viewport corner.

use egui::{Area, Order, Rect, RichText, Stroke, Ui};
use openember_ui::theme;

use crate::camera::ViewButton;

/// What the camera bar asked for this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraAsk {
    /// A view button was pressed.
    pub view: Option<ViewButton>,
    /// The preview orbit was switched on or off.
    pub orbit: Option<bool>,
    /// The frame button was pressed.
    pub frame: bool,
    /// The turntable button was pressed.
    pub turntable: bool,
}

/// Draws the row of view buttons under the pass bar, at the viewport's
/// top-left, and the auto-orbit toggle beside it.
pub fn bar(
    ui: &mut Ui,
    viewport: Rect,
    orbit_on: bool,
    keys: &crate::shortcuts::KeyMap,
) -> CameraAsk {
    use crate::shortcuts::{Command, tip};
    let mut ask = CameraAsk::default();
    // Row 1 of the viewport overlay stack (its own reserved rect; the
    // Library button shares the row at its right end).
    let slot = crate::viewport_bar::slot(viewport, 1);
    let area = Area::new(egui::Id::unique("openember_camera_bar"))
        .order(Order::Middle)
        .fixed_pos(slot.min)
        .constrain_to(slot);
    area.show(ui.ctx(), |ui| {
        ui.set_max_size(egui::vec2(slot.width() - 72.0, slot.height()));
        egui::Frame::new()
            .fill(theme::overlay())
            .stroke(Stroke::new(1.0, theme::line()))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x =
                        openember_ui::design_tokens::tier2::density::comfortable::DENSITY_GAP;
                    for button in ViewButton::ALL {
                        let label = RichText::new(button.label())
                            .size(theme::FONT_SMALL)
                            .color(theme::muted());
                        let command = match button {
                            ViewButton::Front => Some(Command::Front),
                            ViewButton::Right => Some(Command::Right),
                            ViewButton::Top => Some(Command::Top),
                            ViewButton::FrameVolume => Some(Command::FrameShape),
                            ViewButton::Perspective | ViewButton::Back | ViewButton::Left => None,
                        };
                        let response = ui.add(egui::Button::new(label).frame(false));
                        let response = match command {
                            Some(command) => response.on_hover_text(tip(
                                keys,
                                command,
                                &format!("{} view", button.label()),
                            )),
                            None => response,
                        };
                        if response.clicked() {
                            ask.view = Some(button);
                        }
                    }
                    ui.separator();
                    let label = RichText::new("Orbit")
                        .size(theme::FONT_SMALL)
                        .color(if orbit_on {
                            theme::accent()
                        } else {
                            theme::muted()
                        });
                    if ui
                        .selectable_label(orbit_on, label)
                        .on_hover_text("circles the volume while it plays")
                        .clicked()
                    {
                        ask.orbit = Some(!orbit_on);
                    }
                    ui.separator();
                    let turn_label = RichText::new("Turntable")
                        .size(theme::FONT_SMALL)
                        .color(theme::muted());
                    if ui
                        .add(egui::Button::new(turn_label).frame(false))
                        .on_hover_text(
                            "adds a full 360 degree camera orbit over the timeline range",
                        )
                        .clicked()
                    {
                        ask.turntable = true;
                    }
                });
            });
    });
    ask
}
