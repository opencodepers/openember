//! The settings grid of the export inspector.
//!
//! One grid for every format. A row that only belongs to one format appears
//! only while that format is chosen, so the panel never asks for a setting that
//! the run will ignore.

use egui::Ui;
use openember_core::Grid;
use openember_io::export::{ExportSettings, Format};
use openember_render::Pass;

/// Draws the settings. `sim_size` is the solver's grid size, offered as one of
/// the resolution presets.
///
/// `extras` is every extra grid of the Simulation node, as its name and its
/// grid, for the VDB format's list of files.
pub fn draw(ui: &mut Ui, s: &mut ExportSettings, sim_size: u32, extras: &[(String, Grid)]) {
    egui::Grid::new("export_grid")
        .num_columns(2)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            resolution(ui, s, sim_size);
            frames(ui, s);
            ui.label("Frames / second");
            ui.add(egui::DragValue::new(&mut s.fps).range(1..=240));
            ui.end_row();
            ui.label("Pass");
            egui::ComboBox::from_id_salt("export_pass")
                .selected_text(s.pass.clone())
                .show_ui(ui, |ui| {
                    for pass in Pass::ALL {
                        let item =
                            ui.selectable_value(&mut s.pass, pass.name().to_string(), pass.label());
                        if pass == Pass::Pressure {
                            item.on_hover_text("pressure field of the projection solve");
                        }
                    }
                });
            ui.end_row();
            ui.label("Format");
            egui::ComboBox::from_id_salt("export_format")
                .selected_text(s.format.label())
                .show_ui(ui, |ui| {
                    for format in Format::ALL {
                        ui.selectable_value(&mut s.format, format, format.label());
                    }
                });
            ui.end_row();
            ui.label(if s.format == Format::Vdb {
                "Destination folder"
            } else {
                "Folder"
            });
            ui.horizontal(|ui| {
                let mut folder = s.folder.display().to_string();
                if ui
                    .add(egui::TextEdit::singleline(&mut folder).desired_width(168.0))
                    .on_hover_text(if s.format == Format::Vdb {
                        "every VDB file is written directly into this folder"
                    } else {
                        "parent folder of the run folder"
                    })
                    .changed()
                {
                    s.folder = folder.into();
                }
                if s.format != Format::Vdb {
                    ui.label(&s.name);
                }
            });
            ui.end_row();
            if s.format != Format::Vdb {
                aovs(ui, s);
            }
            format_options(ui, s, extras);
            ui.label("Pattern");
            ui.add(egui::TextEdit::singleline(&mut s.pattern).desired_width(210.0));
            ui.end_row();
        });
}

/// The AOV toggles: each one writes its own PNG sequence beside the beauty.
fn aovs(ui: &mut Ui, s: &mut ExportSettings) {
    use openember_io::export::Aov;
    ui.label("AOVs");
    ui.vertical(|ui| {
        for aov in Aov::ALL {
            let mut on = s.aovs.iter().any(|name| name == aov.name());
            if ui
                .checkbox(&mut on, aov.label())
                .on_hover_text(aov.note())
                .changed()
            {
                if on {
                    s.aovs.push(aov.name().to_string());
                } else {
                    s.aovs.retain(|name| name != aov.name());
                }
            }
        }
        ui.label(
            egui::RichText::new(
                "each AOV is its own PNG sequence, and its own EXR layer in a multi-layer file",
            )
            .size(openember_ui::theme::FONT_SMALL)
            .color(openember_ui::theme::muted()),
        );
    });
    ui.end_row();
}

/// The size, with the square presets and a free pair of numbers.
fn resolution(ui: &mut Ui, s: &mut ExportSettings, sim_size: u32) {
    use crate::export_estimate::{SIZE_PRESETS, set_resolution};
    ui.label("Resolution");
    ui.horizontal(|ui| {
        for size in SIZE_PRESETS {
            let active = s.width == size && s.height == size;
            if ui
                .selectable_label(active, size.to_string())
                .on_hover_text(format!("{size} by {size}"))
                .clicked()
            {
                set_resolution(s, size);
            }
        }
        let square = s.width == s.height;
        if ui
            .selectable_label(square && s.width == sim_size, format!("Sim {sim_size}"))
            .on_hover_text("the solver's own grid size")
            .clicked()
        {
            set_resolution(s, sim_size.max(2));
        }
    });
    ui.end_row();
    ui.label("");
    ui.horizontal(|ui| {
        ui.add(egui::DragValue::new(&mut s.width).range(1..=8192));
        ui.label("x");
        ui.add(egui::DragValue::new(&mut s.height).range(1..=8192));
        ui.label(
            egui::RichText::new(format!("{} frame(s)", s.frames()))
                .size(openember_ui::theme::FONT_SMALL)
                .color(openember_ui::theme::muted()),
        );
    });
    ui.end_row();
}

/// The frame range and the step between written frames.
fn frames(ui: &mut Ui, s: &mut ExportSettings) {
    ui.label("Frames");
    ui.horizontal(|ui| {
        ui.add(egui::DragValue::new(&mut s.start).range(0..=9999));
        ui.label("to");
        ui.add(egui::DragValue::new(&mut s.end).range(0..=9999));
        ui.label("step");
        ui.add(egui::DragValue::new(&mut s.step).range(1..=120));
    });
    ui.end_row();
}

/// The rows that belong to one format only.
fn format_options(ui: &mut Ui, s: &mut ExportSettings, extras: &[(String, Grid)]) {
    match s.format {
        Format::Flipbook => {
            ui.label("Tiles");
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut s.columns).range(1..=32));
                ui.label("columns");
                ui.add(egui::DragValue::new(&mut s.rows).range(1..=32));
                ui.label("rows");
            });
            ui.end_row();
        }
        Format::Gif | Format::Mp4 | Format::Animation => {
            ui.label("Quality");
            ui.horizontal(|ui| {
                for quality in ["low", "high"] {
                    ui.selectable_value(&mut s.quality, quality.to_string(), quality);
                }
            });
            ui.end_row();
        }
        Format::Exr | Format::ExrLayers => {
            ui.label("Bits");
            ui.horizontal(|ui| {
                for depth in [16u32, 32] {
                    let label = if depth == 16 { "16 bit" } else { "32 bit" };
                    ui.selectable_value(&mut s.bit_depth, depth, label);
                }
            });
            ui.end_row();
        }
        Format::Vdb => {
            ui.label("Fields");
            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    for field in openember_io::VdbField::ALL {
                        let mut on = s.vdb_fields.contains(&field);
                        let label = match field {
                            openember_io::VdbField::Density => "Density",
                            openember_io::VdbField::Temperature => "Temperature",
                            openember_io::VdbField::Fuel => "Fuel",
                            openember_io::VdbField::Age => "Age",
                            openember_io::VdbField::Velocity => "Velocity",
                        };
                        if ui
                            .checkbox(&mut on, label)
                            .on_hover_text(format!("one {} grid in every VDB file", field.name()))
                            .changed()
                        {
                            if on {
                                s.vdb_fields.push(field);
                            } else {
                                s.vdb_fields.retain(|kept| *kept != field);
                            }
                            s.vdb_fields = openember_io::canonical_fields(&s.vdb_fields);
                        }
                    }
                });
                if s.vdb_fields.is_empty() {
                    ui.label(
                        egui::RichText::new("Tick at least one field to write a VDB file.")
                            .size(openember_ui::theme::FONT_SMALL)
                            .color(openember_ui::theme::danger()),
                    );
                } else {
                    ui.label(
                        egui::RichText::new("one grid per ticked field, in one file a frame")
                            .size(openember_ui::theme::FONT_SMALL)
                            .color(openember_ui::theme::muted()),
                    );
                }
            });
            ui.end_row();
            ui.label("Compression");
            egui::ComboBox::from_id_salt("export_vdb_compression")
                .selected_text(s.vdb_compression.name())
                .show_ui(ui, |ui| {
                    for compression in openember_io::VdbCompression::ALL {
                        ui.selectable_value(
                            &mut s.vdb_compression,
                            compression,
                            compression.name(),
                        );
                    }
                });
            ui.end_row();
            ui.label("Unit scale");
            ui.add(
                egui::DragValue::new(&mut s.vdb_unit_scale)
                    .speed(0.01)
                    .range(0.0001..=1000.0),
            )
            .on_hover_text("metres per VDB unit; 1.0 is metres, use 0.01 for Unreal centimetres");
            ui.end_row();
            ui.label("Up axis");
            ui.horizontal(|ui| {
                for axis in openember_io::VdbUpAxis::ALL {
                    ui.selectable_value(&mut s.vdb_up_axis, axis, axis.label())
                        .on_hover_text(if axis == openember_io::VdbUpAxis::Z {
                            "swaps Y and Z in grid indices and velocity for Z-up programs"
                        } else {
                            "keeps the grid in OpenEmber's Y-up axes"
                        });
                }
            });
            ui.end_row();
            ui.label("Background");
            ui.horizontal(|ui| {
                ui.add(
                    egui::DragValue::new(&mut s.vdb_background)
                        .speed(0.01)
                        .range(-1000.0..=1000.0),
                );
                ui.label(
                    egui::RichText::new("value outside the active voxels")
                        .size(openember_ui::theme::FONT_SMALL)
                        .color(openember_ui::theme::muted()),
                );
            });
            ui.end_row();
            ui.label("Extra grids");
            ui.vertical(|ui| {
                if extras.is_empty() {
                    ui.label(
                        egui::RichText::new("the Simulation node has no extra grid")
                            .size(openember_ui::theme::FONT_SMALL)
                            .color(openember_ui::theme::muted()),
                    );
                }
                // Off by default: a run writes the main grid alone until a
                // grid here is ticked, then that grid gets a file beside it.
                for (name, grid) in extras {
                    let mut on = s.extra_grids.iter().any(|asked| asked == name);
                    let label = format!("{name}  {}³ at {:.4} m", grid.size[0], grid.cell_size);
                    if ui
                        .checkbox(&mut on, label)
                        .on_hover_text("its own VDB file, named after the grid")
                        .changed()
                    {
                        if on {
                            s.extra_grids.push(name.clone());
                        } else {
                            s.extra_grids.retain(|asked| asked != name);
                        }
                    }
                }
            });
            ui.end_row();
        }
        Format::Png => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn vdb_controls_start_with_all_fields_and_a_clear_empty_error() {
        let mut settings = ExportSettings {
            format: Format::Vdb,
            folder: "out".into(),
            name: "plume".into(),
            ..ExportSettings::default()
        };
        assert_eq!(settings.vdb_fields, openember_io::VdbField::ALL);
        assert_eq!(settings.vdb_unit_scale, 1.0);
        assert_eq!(settings.vdb_up_axis, openember_io::VdbUpAxis::Y);
        assert!(settings.validate().is_ok());
        // A zero or negative unit scale is refused before the run starts.
        let mut bad = settings.clone();
        bad.vdb_unit_scale = 0.0;
        let error = bad.validate().expect_err("zero unit scale");
        assert!(error.to_string().contains("unit scale 0"), "{error}");
        bad.vdb_unit_scale = -1.0;
        assert!(bad.validate().is_err(), "negative unit scale is refused");
        bad.vdb_unit_scale = 0.01;
        bad.vdb_up_axis = openember_io::VdbUpAxis::Z;
        assert!(bad.validate().is_ok());
        // Destination folder: VDB files land directly in the chosen folder.
        assert_eq!(settings.run_folder(), PathBuf::from("out"));
        // Unticking every field is refused with a clear message.
        settings.vdb_fields.clear();
        let error = settings.validate().expect_err("empty field list");
        assert!(
            error.to_string().contains("at least one VDB field"),
            "{error}"
        );
        // Ticking a subset is accepted and kept in canonical grid order.
        settings.vdb_fields = openember_io::canonical_fields(&[
            openember_io::VdbField::Velocity,
            openember_io::VdbField::Density,
            openember_io::VdbField::Fuel,
        ]);
        assert_eq!(
            settings.vdb_fields,
            [
                openember_io::VdbField::Density,
                openember_io::VdbField::Fuel,
                openember_io::VdbField::Velocity,
            ]
        );
        assert!(settings.validate().is_ok());
    }

    #[test]
    fn frame_range_errors_are_named_before_start() {
        let settings = ExportSettings {
            format: Format::Vdb,
            start: 10,
            end: 4,
            ..ExportSettings::default()
        };
        let error = settings.validate().expect_err("end before start");
        assert!(error.to_string().contains("end frame 4"), "{error}");
        assert!(error.to_string().contains("start frame 10"), "{error}");
    }

    #[test]
    fn other_formats_keep_their_run_folder() {
        let settings = ExportSettings {
            format: Format::Png,
            folder: "assets/exports".into(),
            name: "plume".into(),
            ..ExportSettings::default()
        };
        assert_eq!(settings.run_folder(), PathBuf::from("assets/exports/plume"));
    }
}
