//! The Statistics window: live solver measurements, in Primer light and dark.
//!
//! Every value comes from the running app: the rolling step timer, the solver
//! grid, the worker count the solver reports and the frame figures. Nothing is
//! estimated. The rows use Primer colours and real Octicons.

use egui::{RichText, Ui};
use openember_ui::{icons, theme};

/// The live figures one frame of the Statistics window shows.
#[derive(Clone, Debug, Default)]
pub struct Live {
    /// Mean solver step time over the rolling window, in milliseconds.
    pub step_ms: f32,
    /// Slowest step in the rolling window, in milliseconds.
    pub max_step_ms: f32,
    /// Whole frame time, in milliseconds.
    pub frame_ms: f32,
    /// Cells the solver visits per second at the mean step time.
    pub cells_per_s: f32,
    /// Grid size on each axis, in cells.
    pub grid: [u32; 3],
    /// Worker threads (CPU solver) or submission queues (GPU solver).
    pub threads: u32,
    /// Substeps the solver chose on the last step.
    pub substeps: u32,
    /// Peak cell velocity the solver measured on the last step, in m/s.
    pub peak_velocity: f32,
    /// CFL number reached on the last step.
    pub cfl: f32,
    /// Adapter or solver name.
    pub adapter: String,
    /// True when the running solver is the GPU queue.
    pub gpu: bool,
}

/// What one row says.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Octicon name.
    pub icon: &'static str,
    /// Row label.
    pub label: &'static str,
    /// Measured value.
    pub value: String,
}

/// The text of a millisecond value, or a dash before the first measurement.
fn ms_text(value: f32) -> String {
    if value > 0.0 && value.is_finite() {
        format!("{value:.2} ms")
    } else {
        "—".to_owned()
    }
}

/// The rows the window draws, in order.
pub fn rows(live: &Live) -> Vec<Row> {
    let step = ms_text(live.step_ms);
    let max = ms_text(live.max_step_ms);
    let frame = ms_text(live.frame_ms);
    let cells = if live.cells_per_s > 0.0 && live.cells_per_s.is_finite() {
        if live.cells_per_s >= 1.0e6 {
            format!("{:.2} Mcell/s", live.cells_per_s / 1.0e6)
        } else {
            format!("{:.0} kcell/s", live.cells_per_s / 1.0e3)
        }
    } else {
        "—".to_owned()
    };
    let threads = if live.gpu {
        format!("{} (GPU queue)", live.threads.max(1))
    } else {
        format!(
            "{} CPU worker{}",
            live.threads.max(1),
            if live.threads == 1 { "" } else { "s" }
        )
    };
    vec![
        Row {
            icon: "clock",
            label: "Step time",
            value: step,
        },
        Row {
            icon: "clock",
            label: "Slowest step",
            value: max,
        },
        Row {
            icon: "hash",
            label: "Grid size",
            value: format!("{} × {} × {}", live.grid[0], live.grid[1], live.grid[2]),
        },
        Row {
            icon: "gear",
            label: "Threads",
            value: threads,
        },
        Row {
            icon: "list-unordered",
            label: "Substeps",
            value: format!("{}", live.substeps.max(1)),
        },
        Row {
            icon: "rocket",
            label: "Peak velocity",
            value: if live.peak_velocity.is_finite() {
                format!("{:.3} m/s", live.peak_velocity)
            } else {
                "—".to_owned()
            },
        },
        Row {
            icon: "graph",
            label: "CFL reached",
            value: if live.cfl.is_finite() {
                format!("{:.3}", live.cfl)
            } else {
                "—".to_owned()
            },
        },
        Row {
            icon: "rocket",
            label: "Throughput",
            value: cells,
        },
        Row {
            icon: "clock",
            label: "Frame time",
            value: frame,
        },
        Row {
            icon: "workflow",
            label: "Solver",
            value: live.adapter.clone(),
        },
    ]
}

/// Draws the Statistics window. `open` is the window's close state.
pub fn window(ctx: &egui::Context, open: &mut bool, live: &Live) {
    let frame = egui::Frame::window(&ctx.style_of(egui::Theme::Dark))
        .fill(theme::surface())
        .stroke(egui::Stroke::new(1.0, theme::line()));
    egui::Window::new("Statistics")
        .open(open)
        .fade_in(false)
        .order(egui::Order::Foreground)
        .frame(frame)
        .default_pos([430.0, 90.0])
        .default_size([430.0, 380.0])
        .min_width(410.0)
        .resizable(false)
        .show(ctx, |ui| {
            header(ui);
            ui.add_space(10.0);
            egui::Frame::new()
                .fill(theme::surface_2())
                .stroke(egui::Stroke::new(1.0, theme::line()))
                .corner_radius(theme::RADIUS_PANEL)
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    egui::Grid::new("openember_statistics_rows")
                        .num_columns(3)
                        .spacing([10.0, 9.0])
                        .show(ui, |ui| {
                            for row in rows(live) {
                                icons::icon(ui, row.icon, 16.0, theme::muted());
                                ui.label(
                                    RichText::new(row.label)
                                        .size(theme::FONT_LABEL)
                                        .color(theme::muted()),
                                );
                                ui.label(
                                    RichText::new(row.value)
                                        .size(theme::FONT_LABEL)
                                        .strong()
                                        .color(theme::text()),
                                );
                                ui.end_row();
                            }
                        });
                });
            ui.add_space(8.0);
            ui.label(
                RichText::new(
                    "Measured live from the running solver. Step time is the mean of the last 30 steps.",
                )
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
            );
        });
}

fn header(ui: &mut Ui) {
    ui.horizontal(|ui| {
        icons::icon(ui, "graph", 20.0, theme::accent());
        ui.add_space(4.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Live statistics")
                    .size(theme::FONT_TITLE)
                    .strong()
                    .color(theme::text()),
            );
            ui.label(
                RichText::new("Measured step time, grid size and solver threads")
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_shows_step_time_grid_and_threads() {
        let live = Live {
            step_ms: 12.34,
            max_step_ms: 20.0,
            frame_ms: 16.0,
            cells_per_s: 2_621_440.0,
            grid: [64, 64, 64],
            threads: 4,
            substeps: 8,
            peak_velocity: 12.5,
            cfl: 0.4,
            adapter: "CPU reference solver".to_owned(),
            gpu: false,
        };
        let rows = rows(&live);
        assert_eq!(rows[0].value, "12.34 ms");
        assert_eq!(rows[2].value, "64 × 64 × 64");
        assert_eq!(rows[3].value, "4 CPU workers");
        assert_eq!(rows[4].value, "8");
        assert_eq!(rows[5].value, "12.500 m/s");
        assert_eq!(rows[6].value, "0.400");
        assert_eq!(rows[7].value, "2.62 Mcell/s");
        for row in &rows {
            assert!(icons::has(row.icon), "{} is not an Octicon", row.icon);
        }
    }

    #[test]
    fn a_gpu_queue_reports_one_submission_thread() {
        let live = Live {
            grid: [128, 128, 128],
            threads: 1,
            gpu: true,
            ..Live::default()
        };
        let rows = rows(&live);
        assert_eq!(rows[3].value, "1 (GPU queue)");
        assert_eq!(rows[0].value, "—");
    }
}
