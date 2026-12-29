//! The Performance panel: live frame budget, per-pass times with sparklines,
//! steady-state aggregates, capture controls and JSON export.
//!
//! Everything here is drawn with Primer tokens and Octicon SVGs from
//! `openember_ui`, so the panel follows the light and dark themes.

use egui::{Align, Layout, RichText, Sense, Stroke, Ui, pos2, vec2};

use openember_core::{
    BenchCase, BenchReport, CaseStatus, CompareCase, CompareStatus, FrameRecord, PROFILE_SPARKLINE,
    PROFILE_WARMUP_SKIP, ProfileAggregate, ProfilePass, Profiler, TimingSummary,
};
use openember_ui::{icons, memory_text, theme};

use crate::bench_state::{BenchState, BenchTab};

/// File the Export button writes, in the current folder.
pub(crate) const EXPORT_FILE: &str = "openember-profile.json";

/// The solver facts the Performance panel shows beside the pass breakdown.
#[derive(Clone, Debug, Default)]
pub(crate) struct SolverInfo {
    /// Grid dimensions.
    pub grid: [u32; 3],
    /// Worker threads (CPU) or the one GPU queue.
    pub threads: u32,
    /// True when the running solver is the GPU queue.
    pub gpu: bool,
    /// Measured device bytes per cell from the solver accounting.
    pub bytes_per_cell: f64,
    /// Substeps the solver chose on the last step.
    pub substeps: u32,
    /// Peak cell velocity the solver measured on the last step, in m/s.
    pub peak_velocity: f32,
    /// CFL number reached on the last step.
    pub cfl: f32,
}

/// One label and value in the Performance panel's solver summary.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SummaryRow {
    /// Octicon name.
    pub icon: &'static str,
    /// Row label.
    pub label: &'static str,
    /// Measured or projected value.
    pub value: String,
}

/// Device bytes a 512³ grid needs at a measured cost a cell. This is the
/// solver's field and texture accounting; a host volume adds 20 bytes a cell.
pub(crate) fn memory_512_bytes(bytes_per_cell: f64) -> Option<u64> {
    if !bytes_per_cell.is_finite() || bytes_per_cell <= 0.0 {
        return None;
    }
    Some((134_217_728f64 * bytes_per_cell) as u64)
}

/// The summary rows: grid, threads, bytes a cell and projected 512³ memory.
pub(crate) fn solver_rows(info: &SolverInfo) -> Vec<SummaryRow> {
    let bytes = if info.bytes_per_cell.is_finite() && info.bytes_per_cell > 0.0 {
        format!("{:.1} B/cell", info.bytes_per_cell)
    } else {
        "—".to_owned()
    };
    let huge = memory_512_bytes(info.bytes_per_cell)
        .map(memory_text)
        .unwrap_or_else(|| "—".to_owned());
    let threads = if info.gpu {
        format!("{} (GPU queue)", info.threads.max(1))
    } else {
        format!(
            "{} CPU worker{}",
            info.threads.max(1),
            if info.threads == 1 { "" } else { "s" }
        )
    };
    let grid = if info.grid == [0; 3] {
        "—".to_owned()
    } else {
        format!("{} × {} × {}", info.grid[0], info.grid[1], info.grid[2])
    };
    vec![
        SummaryRow {
            icon: "hash",
            label: "Grid",
            value: grid,
        },
        SummaryRow {
            icon: "gear",
            label: "Threads",
            value: threads,
        },
        SummaryRow {
            icon: "square",
            label: "Bytes a cell",
            value: bytes,
        },
        SummaryRow {
            icon: "rocket",
            label: "512³ solver memory",
            value: huge,
        },
        SummaryRow {
            icon: "list-unordered",
            label: "Substeps",
            value: if info.substeps > 0 {
                format!("{}", info.substeps)
            } else {
                "—".to_owned()
            },
        },
        SummaryRow {
            icon: "rocket",
            label: "Peak velocity",
            value: if info.peak_velocity.is_finite() && info.peak_velocity > 0.0 {
                format!("{:.3} m/s", info.peak_velocity)
            } else if info.peak_velocity == 0.0 {
                "0.000 m/s".to_owned()
            } else {
                "—".to_owned()
            },
        },
        SummaryRow {
            icon: "graph",
            label: "CFL reached",
            value: if info.cfl.is_finite() {
                format!("{:.3}", info.cfl)
            } else {
                "—".to_owned()
            },
        },
    ]
}

/// Draws the Performance window. `open` is the window's close state. Returns a
/// status line when the user exported the profile or an action changed state.
pub(crate) fn window(
    ctx: &egui::Context,
    open: &mut bool,
    profiler: &mut Profiler,
    solver: &SolverInfo,
    note: &mut String,
    bench: &mut BenchState,
) -> Option<String> {
    let mut message = None;
    let frame = egui::Frame::window(&ctx.style_of(egui::Theme::Dark))
        .fill(theme::surface())
        .stroke(Stroke::new(1.0, theme::line()));
    egui::Window::new("Performance")
        .open(open)
        .fade_in(false)
        .order(egui::Order::Foreground)
        .frame(frame)
        .default_pos([220.0, 84.0])
        .default_size([1000.0, 820.0])
        .min_width(960.0)
        .resizable(true)
        .show(ctx, |ui| {
            bench.poll();
            header(ui);
            ui.add_space(8.0);
            tabs(ui, &mut bench.tab);
            ui.add_space(10.0);
            match bench.tab {
                BenchTab::Profile => {
                    controls(ui, profiler, note, &mut message);
                    ui.add_space(10.0);
                    budget_section(ui, profiler);
                    ui.add_space(10.0);
                    solver_section(ui, solver);
                    ui.add_space(12.0);
                    table_section(ui, profiler);
                    if !note.is_empty() {
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(note.as_str())
                                .size(theme::FONT_SMALL)
                                .color(theme::muted()),
                        );
                    }
                }
                BenchTab::Benchmark => bench_section(ui, bench, &mut message),
            }
        });
    // Closing the window ends a capture so it never runs unseen.
    if !*open && profiler.is_capturing() {
        profiler.stop_capture();
    }
    message
}

fn header(ui: &mut Ui) {
    ui.horizontal(|ui| {
        icons::icon(ui, "clock", 20.0, theme::accent());
        ui.add_space(4.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Performance")
                    .size(theme::FONT_TITLE)
                    .strong()
                    .color(theme::text()),
            );
            ui.label(
                RichText::new(
                    "Per-pass frame profile, budget and steady-state aggregates, benchmark report",
                )
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            theme::badge(ui, "J", theme::surface_3(), theme::muted())
                .on_hover_text("Toggle the Performance panel and capture");
        });
    });
}

/// A Primer underline tab: accent line when selected, neutral text otherwise.
fn tab_button(ui: &mut Ui, label: &str, icon: &'static str, selected: bool) -> bool {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        egui::FontId::proportional(theme::FONT_LABEL),
        theme::text(),
    );
    let width = 14.0 + 6.0 + galley.size().x + 20.0;
    let height = 32.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let colour = if selected {
        theme::text()
    } else {
        theme::muted()
    };
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect, 4.0, theme::hover_fill());
    }
    let icon_rect = egui::Rect::from_min_size(
        pos2(rect.left() + 8.0, rect.center().y - 7.0),
        vec2(14.0, 14.0),
    );
    icons::paint_icon(ui.ctx(), painter, icon, icon_rect, colour);
    painter.galley(
        pos2(
            icon_rect.right() + 6.0,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        colour,
    );
    if selected {
        let line = egui::Rect::from_min_size(
            pos2(rect.left() + 4.0, rect.bottom() - 2.0),
            vec2(rect.width() - 8.0, 2.0),
        );
        painter.rect_filled(line, 1.0, theme::accent());
    }
    response.clicked()
}

fn tabs(ui: &mut Ui, tab: &mut BenchTab) {
    ui.horizontal(|ui| {
        if tab_button(ui, "Profile", "clock", *tab == BenchTab::Profile) {
            *tab = BenchTab::Profile;
        }
        ui.add_space(4.0);
        if tab_button(ui, "Benchmark", "beaker", *tab == BenchTab::Benchmark) {
            *tab = BenchTab::Benchmark;
        }
    });
    ui.add_space(2.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, theme::line());
}

/// The value text of one case: a measured number with its unit, or `skipped`.
pub(crate) fn case_value_text(case: &BenchCase) -> String {
    match case.status {
        CaseStatus::Measured => match case.value {
            Some(value) => format!("{value:.3} {}", case.unit),
            None => "—".to_owned(),
        },
        CaseStatus::Skipped => "skipped".to_owned(),
    }
}

/// Summary rows for the report header: only fields the report carries.
pub(crate) fn report_rows(report: &BenchReport) -> Vec<(String, String)> {
    vec![
        ("Machine".to_owned(), report.machine.clone()),
        ("OS".to_owned(), report.os.clone()),
        ("CPU".to_owned(), report.cpu.clone()),
        (
            "GPU".to_owned(),
            report
                .gpu
                .clone()
                .unwrap_or_else(|| "none found".to_owned()),
        ),
        (
            "Driver".to_owned(),
            report
                .driver
                .clone()
                .unwrap_or_else(|| "none found".to_owned()),
        ),
        ("Commit".to_owned(), report.commit.clone()),
        ("Date (UTC)".to_owned(), report.date.clone()),
        ("Version".to_owned(), report.app_version.clone()),
        (
            "Cases".to_owned(),
            format!(
                "{} measured, {} skipped",
                report.measured_count(),
                report.skipped_count()
            ),
        ),
    ]
}

fn bench_section(ui: &mut Ui, bench: &mut BenchState, message: &mut Option<String>) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Performance close-out benchmark")
                    .size(theme::FONT_LABEL)
                    .strong()
                    .color(theme::text()),
            );
            ui.label(
                RichText::new("256³ step at 1, 2 and 4 threads, 512³ memory, GPU viewport, sparse vs dense and VDB sequence")
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_enabled_ui(!bench.running, |ui| {
                if theme::primary_button(ui, "Run benchmark")
                    .on_hover_text("Measure this machine and write bench-report.json and bench-report.md")
                    .clicked()
                {
                    bench.start(ui.ctx());
                    *message = Some("Benchmark started".to_owned());
                }
            });
        });
    });
    if bench.running {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            icons::icon(ui, "sync", 13.0, theme::accent());
            ui.label(
                RichText::new("Running benchmark…")
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
        });
    } else if let Some(text) = &bench.message {
        ui.add_space(4.0);
        ui.label(
            RichText::new(text.as_str())
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
    }
    ui.add_space(8.0);
    // Baseline chooser: a stored bench-report.json to compare every case with.
    egui::Frame::new()
        .fill(theme::surface_2())
        .stroke(Stroke::new(1.0, theme::line()))
        .corner_radius(theme::RADIUS_PANEL)
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                icons::icon(ui, "arrow-left", 13.0, theme::muted());
                ui.label(
                    RichText::new("Baseline")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut bench.baseline_text)
                        .desired_width(360.0)
                        .hint_text("bench-baseline.json"),
                )
                .on_hover_text("Path to a stored bench-report.json to compare with");
                if theme::button(ui, "Load baseline")
                    .on_hover_text("Read this bench-report.json and compare every case with it")
                    .clicked()
                {
                    bench.load_baseline();
                }
                if bench.baseline.is_some() && theme::button(ui, "Clear").clicked() {
                    bench.clear_baseline();
                }
                if let Some(baseline) = &bench.baseline {
                    ui.label(
                        RichText::new(format!(
                            "{} · {} · {}",
                            baseline.app_version, baseline.date, baseline.machine
                        ))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                    )
                    .on_hover_text(format!(
                        "Baseline report from {} on {}",
                        baseline.date, baseline.machine
                    ));
                }
            });
            if let Some(error) = &bench.baseline_error {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    icons::icon(ui, "alert", 13.0, theme::negative());
                    ui.label(
                        RichText::new(error.as_str())
                            .size(theme::FONT_SMALL)
                            .color(theme::negative()),
                    );
                });
            }
        });
    let comparison = bench.comparison();
    if let Some(compare) = &comparison {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if compare.passed {
                icons::icon(ui, "check-circle", 14.0, theme::positive());
                ui.label(
                    RichText::new(compare.summary())
                        .size(theme::FONT_LABEL)
                        .strong()
                        .color(theme::positive()),
                );
            } else {
                icons::icon(ui, "x-circle", 14.0, theme::negative());
                ui.label(
                    RichText::new(compare.summary())
                        .size(theme::FONT_LABEL)
                        .strong()
                        .color(theme::negative()),
                );
            }
        });
    }
    ui.add_space(8.0);
    let Some(report) = &bench.report else {
        egui::Frame::new()
            .fill(theme::surface_2())
            .stroke(Stroke::new(1.0, theme::line()))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                ui.set_min_height(420.0);
                ui.vertical_centered(|ui| {
                    ui.add_space(96.0);
                    icons::icon(ui, "beaker", 28.0, theme::muted());
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("No benchmark has run yet")
                            .size(theme::FONT_LABEL)
                            .strong()
                            .color(theme::text()),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Run the benchmark to measure this machine. It writes bench-report.json and bench-report.md and shows only the numbers it measured.")
                            .size(theme::FONT_SMALL)
                            .color(theme::muted()),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!("Report file: {}", bench.report_path.display()))
                            .size(theme::FONT_SMALL)
                            .color(theme::faint()),
                    );
                });
            });
        return;
    };
    egui::Frame::new()
        .fill(theme::surface_2())
        .stroke(Stroke::new(1.0, theme::line()))
        .corner_radius(theme::RADIUS_PANEL)
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            egui::Grid::new("openember_bench_meta")
                .num_columns(4)
                .spacing([18.0, 6.0])
                .min_col_width(0.0)
                .show(ui, |ui| {
                    let rows = report_rows(report);
                    for pair in rows.chunks(2) {
                        for (label, value) in pair {
                            ui.label(
                                RichText::new(label.as_str())
                                    .size(theme::FONT_SMALL)
                                    .color(theme::muted()),
                            );
                            ui.label(
                                RichText::new(value.as_str())
                                    .size(theme::FONT_LABEL)
                                    .color(theme::text()),
                            );
                        }
                        if pair.len() == 1 {
                            ui.label("");
                            ui.label("");
                        }
                        ui.end_row();
                    }
                });
        });
    ui.add_space(10.0);
    egui::Frame::new()
        .fill(theme::surface_2())
        .stroke(Stroke::new(1.0, theme::line()))
        .corner_radius(theme::RADIUS_PANEL)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .max_height(500.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Grid::new("openember_bench_cases")
                        .num_columns(4)
                        .spacing([12.0, 7.0])
                        .min_col_width(0.0)
                        .striped(false)
                        .show(ui, |ui| {
                            for (text, width) in [
                                ("Status", 70.0),
                                ("Case", 315.0),
                                ("Value", 115.0),
                                ("Compare with baseline", 165.0),
                                ("Machine and what it measured", 218.0),
                            ] {
                                ui.add_sized(
                                    [width, 18.0],
                                    egui::Label::new(
                                        RichText::new(text)
                                            .size(theme::FONT_SMALL)
                                            .strong()
                                            .color(theme::muted()),
                                    )
                                    .truncate(),
                                );
                                if width == 218.0 {
                                    ui.label("");
                                    break;
                                }
                            }
                            ui.end_row();
                            for case in &report.cases {
                                match case.status {
                                    CaseStatus::Measured => {
                                        ui.horizontal(|ui| {
                                            icons::icon(
                                                ui,
                                                "check-circle",
                                                13.0,
                                                theme::positive(),
                                            );
                                            ui.label(
                                                RichText::new("measured")
                                                    .size(theme::FONT_SMALL)
                                                    .color(theme::positive()),
                                            );
                                        });
                                    }
                                    CaseStatus::Skipped => {
                                        ui.horizontal(|ui| {
                                            icons::icon(ui, "circle-slash", 13.0, theme::muted());
                                            ui.label(
                                                RichText::new("skipped")
                                                    .size(theme::FONT_SMALL)
                                                    .color(theme::muted()),
                                            );
                                        });
                                    }
                                }
                                ui.add_sized(
                                    [315.0, 18.0],
                                    egui::Label::new(
                                        RichText::new(case.name.as_str())
                                            .size(theme::FONT_LABEL)
                                            .color(theme::text()),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(format!("{} ({})", case.name, case.id));
                                let value = case_value_text(case);
                                ui.add_sized(
                                    [115.0, 18.0],
                                    egui::Label::new(
                                        RichText::new(value)
                                            .size(theme::FONT_LABEL)
                                            .strong()
                                            .color(if case.status == CaseStatus::Measured {
                                                theme::text()
                                            } else {
                                                theme::muted()
                                            }),
                                    )
                                    .truncate(),
                                );
                                let compared = comparison.as_ref().and_then(|compare| {
                                    compare.cases.iter().find(|entry| entry.id == case.id)
                                });
                                let (compare_text, compare_color, compare_tip) =
                                    compare_cell(compared);
                                ui.add_sized(
                                    [165.0, 18.0],
                                    egui::Label::new(
                                        RichText::new(compare_text)
                                            .size(theme::FONT_SMALL)
                                            .strong()
                                            .color(compare_color),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(compare_tip);
                                let detail = match case.status {
                                    CaseStatus::Measured => {
                                        let mut text = format!(
                                            "{} · {} · {}",
                                            case.machine, case.metric, case.detail
                                        );
                                        if let (Some(min), Some(max)) = (case.min, case.max)
                                            && min != max
                                        {
                                            text.push_str(&format!(
                                                " · min {min:.3}, max {max:.3} {}",
                                                case.unit
                                            ));
                                        }
                                        for (key, number) in &case.extra {
                                            text.push_str(&format!(" · {key} {number:.3}"));
                                        }
                                        text
                                    }
                                    CaseStatus::Skipped => format!(
                                        "{} · {} · {}",
                                        case.machine,
                                        case.reason.as_deref().unwrap_or("not run"),
                                        case.detail
                                    ),
                                };
                                ui.add_sized(
                                    [218.0, 18.0],
                                    egui::Label::new(
                                        RichText::new(detail.as_str())
                                            .size(theme::FONT_SMALL)
                                            .color(theme::muted()),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(detail);
                                ui.end_row();
                            }
                        });
                });
        });
}

/// Text, colour and hover tip for one case in the Compare with baseline
/// column. Without a baseline every row shows a muted dash.
fn compare_cell(case: Option<&CompareCase>) -> (String, egui::Color32, String) {
    let Some(case) = case else {
        return (
            "—".to_owned(),
            theme::muted(),
            "Load a baseline bench-report.json to compare every case with it".to_owned(),
        );
    };
    match case.status {
        CompareStatus::Faster => {
            let percent = case.delta_percent.unwrap_or(0.0).abs();
            (
                format!("{percent:.1}% faster"),
                theme::positive(),
                format!(
                    "Baseline {:.3} {} -> current {:.3} {}",
                    case.baseline.unwrap_or(0.0),
                    case.unit,
                    case.current.unwrap_or(0.0),
                    case.unit
                ),
            )
        }
        CompareStatus::Slower => {
            let percent = case.delta_percent.unwrap_or(0.0);
            let text = if case.regressed {
                format!("+{percent:.1}% slower · regressed")
            } else {
                format!("+{percent:.1}% slower")
            };
            let color = if case.regressed {
                theme::negative()
            } else {
                theme::text()
            };
            let tip = if case.regressed {
                format!(
                    "Baseline {:.3} {} -> current {:.3} {}; past the {:.1}% threshold",
                    case.baseline.unwrap_or(0.0),
                    case.unit,
                    case.current.unwrap_or(0.0),
                    case.unit,
                    openember_core::BENCH_REGRESSION_THRESHOLD_PERCENT
                )
            } else {
                format!(
                    "Baseline {:.3} {} -> current {:.3} {}; within the {:.1}% threshold",
                    case.baseline.unwrap_or(0.0),
                    case.unit,
                    case.current.unwrap_or(0.0),
                    case.unit,
                    openember_core::BENCH_REGRESSION_THRESHOLD_PERCENT
                )
            };
            (text, color, tip)
        }
        CompareStatus::New => (
            "new".to_owned(),
            theme::accent_deep(),
            "This case is not in the baseline report".to_owned(),
        ),
        CompareStatus::Skipped => (
            "skipped".to_owned(),
            theme::muted(),
            case.reason
                .clone()
                .unwrap_or_else(|| "One report skipped this case".to_owned()),
        ),
        CompareStatus::Removed => (
            "removed".to_owned(),
            theme::muted(),
            "This case is in the baseline report but not in the current report".to_owned(),
        ),
    }
}

fn controls(ui: &mut Ui, profiler: &mut Profiler, note: &mut String, message: &mut Option<String>) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Frame budget")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        let mut budget = profiler.budget_ms();
        let response = ui.add(
            egui::DragValue::new(&mut budget)
                .speed(0.5)
                .range(0.1..=100_000.0)
                .suffix(" ms")
                .max_decimals(1),
        );
        if response.changed() {
            profiler.set_budget_ms(budget);
        }
        ui.add_space(12.0);
        let capturing = profiler.is_capturing();
        let (glyph, label) = if capturing {
            ("stop", "Stop capture")
        } else {
            ("play", "Start capture")
        };
        if icons::icon_text_button(
            ui,
            glyph,
            13.0,
            label,
            theme::FONT_LABEL,
            theme::accent_deep(),
            "Start or stop a capture. The active hotkey toggles the panel and the capture together.",
        )
        .clicked()
        {
            let now = profiler.toggle_capture();
            *note = if now {
                "Capture started".to_string()
            } else {
                "Capture stopped".to_string()
            };
        }
        ui.add_space(4.0);
        let has_frames = !profiler.records().is_empty();
        let export = ui.add_enabled(
            has_frames,
            egui::Button::new(
                RichText::new("Export JSON")
                    .size(theme::FONT_LABEL)
                    .color(if has_frames {
                        theme::text()
                    } else {
                        theme::faint()
                    }),
            )
            .corner_radius(theme::RADIUS_CONTROL),
        );
        if export
            .on_hover_text("Write openember-profile.json in the current folder")
            .clicked()
        {
            match export_report(&profiler.report()) {
                Ok(path) => {
                    let text = format!(
                        "Exported {} frames to {}",
                        profiler.records().len(),
                        path.display()
                    );
                    *note = text.clone();
                    *message = Some(text);
                }
                Err(error) => {
                    *note = format!("Export failed: {error}");
                }
            }
        }
        ui.add_space(8.0);
        let frames = profiler.records().len();
        let steady = frames.saturating_sub(profiler.warmup_skip());
        let state = if capturing { "Capturing" } else { "Stopped" };
        theme::badge(
            ui,
            &format!("{state}: {frames} frames, {steady} steady"),
            if capturing {
                theme::success_muted()
            } else {
                theme::surface_3()
            },
            if capturing {
                theme::positive()
            } else {
                theme::muted()
            },
        );
    });
}

fn export_report(report: &openember_core::ProfileReport) -> Result<std::path::PathBuf, String> {
    let directory = std::env::current_dir().map_err(|error| error.to_string())?;
    let path = directory.join(EXPORT_FILE);
    std::fs::write(&path, report.to_json()).map_err(|error| error.to_string())?;
    Ok(path)
}

fn solver_section(ui: &mut Ui, solver: &SolverInfo) {
    egui::Frame::new()
        .fill(theme::surface_2())
        .stroke(Stroke::new(1.0, theme::line()))
        .corner_radius(theme::RADIUS_PANEL)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            egui::Grid::new("openember_profiler_solver_rows")
                .num_columns(4)
                .spacing([14.0, 7.0])
                .min_col_width(0.0)
                .show(ui, |ui| {
                    for row in solver_rows(solver) {
                        ui.horizontal(|ui| {
                            icons::icon(ui, row.icon, 14.0, theme::muted());
                            ui.label(
                                RichText::new(row.label)
                                    .size(theme::FONT_LABEL)
                                    .color(theme::muted()),
                            );
                        });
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
}

fn budget_section(ui: &mut Ui, profiler: &Profiler) {
    let budget = profiler.budget_ms();
    let last = profiler.last();
    let total = last.map(FrameRecord::total_ms).unwrap_or(0.0);
    let over = last.is_some_and(|record| record.total_ms() > budget);
    let fraction = if budget > 0.0 {
        (total / budget).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let width = ui.available_width().max(320.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 26.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let bar = egui::Rect::from_min_size(
        pos2(rect.left(), rect.top() + 8.0),
        vec2(rect.width(), 10.0),
    );
    painter.rect_filled(bar, theme::RADIUS_SMALL as f32, theme::track());
    if fraction > 0.0 {
        let fill = egui::Rect::from_min_size(
            bar.min,
            vec2((bar.width() * fraction).max(2.0), bar.height()),
        );
        let colour = if over {
            theme::negative()
        } else {
            theme::accent()
        };
        painter.rect_filled(fill, theme::RADIUS_SMALL as f32, colour);
    }
    painter.rect_stroke(
        bar,
        theme::RADIUS_SMALL as f32,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
    ui.horizontal(|ui| match last {
        Some(record) => {
            ui.label(
                RichText::new(format!(
                    "Frame {}: {:.2} ms of {:.1} ms budget ({:.0}%)",
                    record.frame,
                    total,
                    budget,
                    if budget > 0.0 {
                        total / budget * 100.0
                    } else {
                        0.0
                    }
                ))
                .size(theme::FONT_LABEL)
                .strong()
                .color(theme::text()),
            );
            if over {
                warning_badge(ui, "Over budget");
            } else {
                theme::badge(
                    ui,
                    "Within budget",
                    theme::success_muted(),
                    theme::positive(),
                );
            }
            ui.label(
                RichText::new(format!(
                    "sim {:.2} ms / render {:.2} ms",
                    record.total_sim_ms, record.total_render_ms
                ))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
            );
        }
        None => {
            ui.label(
                RichText::new("Waiting for the first frame to be recorded")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
        }
    });
}

fn warning_badge(ui: &mut Ui, text: &str) {
    egui::Frame::new()
        .fill(theme::danger_muted())
        .corner_radius(egui::CornerRadius::same(theme::RADIUS_SMALL))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                icons::icon(ui, "alert", 12.0, theme::negative());
                ui.label(
                    RichText::new(text)
                        .size(theme::FONT_SMALL)
                        .strong()
                        .color(theme::negative()),
                );
            });
        });
}

fn format_timing(value: f32) -> String {
    if value >= 100.0 {
        format!("{value:.0}")
    } else if value >= 10.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    }
}

fn table_section(ui: &mut Ui, profiler: &Profiler) {
    let aggregates = profiler.aggregates();
    let steady = aggregates.steady.as_ref();
    let view = steady.or(aggregates.all.as_ref());
    let last = profiler.last();
    let budget = profiler.budget_ms();
    let total_now = last.map(FrameRecord::total_ms).unwrap_or(0.0);

    ui.horizontal(|ui| {
        let text = match steady {
            Some(aggregate) => format!(
                "Steady state: {} frames after the {PROFILE_WARMUP_SKIP}-frame warm-up",
                aggregate.frames
            ),
            None => match aggregates.all.as_ref() {
                Some(all) => format!(
                    "Warming up: {} of {PROFILE_WARMUP_SKIP} frames collected",
                    all.frames.min(PROFILE_WARMUP_SKIP)
                ),
                None => "No frames yet".to_string(),
            },
        };
        ui.label(
            RichText::new(text)
                .size(theme::FONT_LABEL)
                .strong()
                .color(theme::text()),
        );
        ui.label(
            RichText::new(format!(
                "Budget {:.1} ms. Aggregate warning when the median is over budget.",
                budget
            ))
            .size(theme::FONT_SMALL)
            .color(theme::muted()),
        );
    });
    ui.add_space(6.0);

    egui::Frame::new()
        .fill(theme::surface_2())
        .stroke(Stroke::new(1.0, theme::line()))
        .corner_radius(theme::RADIUS_PANEL)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            let width = ui.available_width();
            egui::ScrollArea::vertical()
                .max_height(360.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Grid::new("openember_profiler_table")
                        .num_columns(10)
                        .spacing([8.0, 6.0])
                        .min_col_width(0.0)
                        .striped(false)
                        .show(ui, |ui| {
                            table_header(ui);
                            for pass in ProfilePass::ALL {
                                let now = last.map(|record| record.pass_ms(pass)).unwrap_or(0.0);
                                let percent = if total_now > 0.0 {
                                    now / total_now * 100.0
                                } else {
                                    0.0
                                };
                                let summary = view
                                    .and_then(|aggregate| aggregate.passes.get(pass.key()))
                                    .copied()
                                    .unwrap_or_default();
                                ui.add_sized(
                                    [188.0, 18.0],
                                    egui::Label::new(
                                        RichText::new(pass.label())
                                            .size(theme::FONT_LABEL)
                                            .color(theme::text()),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(pass.description());
                                numeric(ui, &format_timing(now), false);
                                numeric(ui, &format!("{percent:.1}%"), false);
                                sparkline(
                                    ui,
                                    &profiler.sparkline(pass),
                                    budget,
                                    summary.over_budget,
                                );
                                aggregate_cells(ui, summary);
                                if summary.over_budget {
                                    warning_badge(ui, "Over");
                                } else {
                                    ui.label("");
                                }
                                ui.end_row();
                            }
                            total_row(ui, view, total_now, budget, width);
                        });
                });
        });
}

fn table_header(ui: &mut Ui) {
    let label = |ui: &mut Ui, text: &str, width: f32| {
        ui.add_sized(
            [width, 18.0],
            egui::Label::new(
                RichText::new(text)
                    .size(theme::FONT_SMALL)
                    .strong()
                    .color(theme::muted()),
            )
            .truncate(),
        );
    };
    label(ui, "Pass", 188.0);
    label(ui, "Now ms", 58.0);
    label(ui, "% frame", 52.0);
    label(ui, "Last 120", 122.0);
    label(ui, "min", 48.0);
    label(ui, "median", 56.0);
    label(ui, "mean", 52.0);
    label(ui, "p95", 48.0);
    label(ui, "max", 48.0);
    label(ui, "Warn", 44.0);
    ui.end_row();
}

fn numeric(ui: &mut Ui, text: &str, strong: bool) {
    let mut rich = RichText::new(text)
        .size(theme::FONT_LABEL)
        .color(theme::text());
    if strong {
        rich = rich.strong();
    }
    ui.add_sized([54.0, 18.0], egui::Label::new(rich).truncate());
}

fn aggregate_cells(ui: &mut Ui, summary: TimingSummary) {
    numeric(ui, &format_timing(summary.min_ms), false);
    numeric(ui, &format_timing(summary.median_ms), true);
    numeric(ui, &format_timing(summary.mean_ms), false);
    numeric(ui, &format_timing(summary.p95_ms), false);
    numeric(ui, &format_timing(summary.max_ms), false);
}

fn total_row(
    ui: &mut Ui,
    view: Option<&ProfileAggregate>,
    total_now: f32,
    budget: f32,
    width: f32,
) {
    let _ = width;
    let total = view.map(|aggregate| aggregate.total).unwrap_or_default();
    let over_now = total_now > budget;
    ui.horizontal(|ui| {
        icons::icon(ui, "graph", 12.0, theme::accent());
        ui.label(
            RichText::new("Total frame")
                .size(theme::FONT_LABEL)
                .strong()
                .color(theme::text()),
        );
        if over_now {
            warning_badge(ui, "Over");
        }
    });
    numeric(ui, &format_timing(total_now), true);
    let percent = if total_now > 0.0 { 100.0 } else { 0.0 };
    numeric(ui, &format!("{percent:.1}%"), false);
    sparkline(ui, &[], budget, total.over_budget);
    aggregate_cells(ui, total);
    if total.over_budget {
        warning_badge(ui, "Over");
    } else {
        ui.label("");
    }
    ui.end_row();
}

/// A 120-frame sparkline of one pass, scaled to its own maximum and the budget.
fn sparkline(ui: &mut Ui, values: &[f32], budget: f32, over_budget: bool) {
    let (rect, response) = ui.allocate_exact_size(vec2(122.0, 18.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3.0, theme::surface());
    let inner = rect.shrink2(vec2(2.0, 3.0));
    painter.line_segment(
        [
            pos2(inner.left(), inner.bottom()),
            pos2(inner.right(), inner.bottom()),
        ],
        Stroke::new(1.0, theme::line_muted()),
    );
    if values.is_empty() {
        return;
    }
    let scale = values
        .iter()
        .copied()
        .filter(|value| value.is_finite() && *value > 0.0)
        .fold(budget.max(0.001), f32::max);
    let colour = if over_budget {
        theme::negative()
    } else {
        theme::accent()
    };
    let count = values.len().min(PROFILE_SPARKLINE);
    let step = if count > 1 {
        inner.width() / (PROFILE_SPARKLINE - 1) as f32
    } else {
        0.0
    };
    let start = PROFILE_SPARKLINE - count;
    let points: Vec<egui::Pos2> = values
        .iter()
        .rev()
        .take(count)
        .rev()
        .enumerate()
        .map(|(index, value)| {
            let x = inner.left() + step * (start + index) as f32;
            let value = if value.is_finite() {
                value.max(0.0)
            } else {
                0.0
            };
            let y = inner.bottom() - (value / scale).clamp(0.0, 1.0) * inner.height();
            pos2(x, y)
        })
        .collect();
    if points.len() == 1 {
        painter.circle_filled(points[0], 1.5, colour);
    } else if points.len() > 1 {
        painter.add(egui::Shape::line(points, Stroke::new(1.25, colour)));
    }
    response.on_hover_text(format!(
        "Last {} frames, peak {:.2} ms",
        count,
        values
            .iter()
            .copied()
            .filter(|value| value.is_finite())
            .fold(0.0f32, f32::max)
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_export_file_name_is_stable() {
        assert_eq!(EXPORT_FILE, "openember-profile.json");
    }

    #[test]
    fn the_panel_icons_are_octicons() {
        for name in [
            "clock",
            "play",
            "stop",
            "alert",
            "graph",
            "beaker",
            "check-circle",
            "circle-slash",
            "sync",
        ] {
            assert!(icons::has(name), "{name} is not an Octicon");
        }
    }

    fn bench_report() -> BenchReport {
        BenchReport::new(
            "2026-12-27T22:00:00Z".to_owned(),
            "0.51.0".to_owned(),
            "abc123".to_owned(),
            "vm-host".to_owned(),
            "Ubuntu 24.04".to_owned(),
            "x86_64".to_owned(),
            "Test CPU 4 vCPU".to_owned(),
            4,
            None,
            None,
            vec![
                BenchCase::measured(
                    "sim_256_threads_4",
                    "256³ simulation step, 4 threads",
                    "ms/step",
                    "ms",
                    "vm-host",
                    vec![1.0, 3.0, 2.0],
                    "fixed substeps",
                ),
                BenchCase::skipped(
                    "viewport_frame",
                    "Viewport frame time, GPU timestamps",
                    "ms/frame",
                    "ms",
                    "vm-host",
                    "no real GPU adapter: llvmpipe",
                    "a software adapter is not a hardware GPU",
                ),
            ],
        )
        .expect("report")
    }

    #[test]
    fn the_bench_tab_draws_empty_then_filled_with_real_values_only() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut profiler = Profiler::new();
        let solver = SolverInfo::default();
        let mut note = String::new();
        let mut bench = BenchState::new();
        bench.tab = BenchTab::Benchmark;
        bench.report_path = std::path::PathBuf::from("bench-report.json");
        // Empty state: no report, no values.
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = window(
                ui.ctx(),
                &mut open,
                &mut profiler,
                &solver,
                &mut note,
                &mut bench,
            );
        });
        output.textures_delta.clear();
        assert!(bench.report.is_none());
        // Filled state: every row comes from the report.
        bench.set_report(bench_report());
        let report = bench.report.as_ref().expect("a report");
        assert_eq!(case_value_text(&report.cases[0]), "2.000 ms");
        assert_eq!(case_value_text(&report.cases[1]), "skipped");
        assert_eq!(report.cases[0].machine, "vm-host");
        let rows = report_rows(report);
        assert!(
            rows.iter()
                .any(|(label, value)| label == "Machine" && value == "vm-host")
        );
        assert!(
            rows.iter()
                .any(|(label, value)| label == "Cases" && value == "1 measured, 1 skipped")
        );
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = window(
                ui.ctx(),
                &mut open,
                &mut profiler,
                &solver,
                &mut note,
                &mut bench,
            );
        });
        output.textures_delta.clear();
        assert!(bench.report.is_some());
        // No baseline: the compare column shows a dash and no pass/fail line.
        let (text, _, _) = compare_cell(None);
        assert_eq!(text, "—");
        // Faster baseline: 50% lower than the stored 4.0 ms baseline.
        let mut faster = bench_report();
        faster.cases[0].value = Some(4.0);
        faster.cases[0].median = Some(4.0);
        faster.cases[0].min = Some(4.0);
        faster.cases[0].max = Some(4.0);
        faster.cases[0].runs = vec![4.0];
        bench.set_baseline(faster);
        let compare = bench.comparison().expect("comparison");
        assert!(compare.passed);
        let (text, colour, _) = compare_cell(Some(&compare.cases[0]));
        assert_eq!(text, "50.0% faster");
        assert_eq!(colour, theme::positive());
        let (skipped, _, _) = compare_cell(Some(&compare.cases[1]));
        assert_eq!(skipped, "skipped");
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = window(
                ui.ctx(),
                &mut open,
                &mut profiler,
                &solver,
                &mut note,
                &mut bench,
            );
        });
        output.textures_delta.clear();
        // Regression baseline: 1.0 ms stored against the measured 2.0 ms is
        // 100% slower and past the 10% threshold, so the line turns to FAIL.
        let mut slower = bench_report();
        slower.cases[0].value = Some(1.0);
        slower.cases[0].median = Some(1.0);
        slower.cases[0].min = Some(1.0);
        slower.cases[0].max = Some(1.0);
        slower.cases[0].runs = vec![1.0];
        bench.set_baseline(slower);
        let compare = bench.comparison().expect("comparison");
        assert!(!compare.passed);
        assert!(compare.summary().starts_with("FAIL: 1 case regressed"));
        let (text, colour, _) = compare_cell(Some(&compare.cases[0]));
        assert!(
            text.contains("slower") && text.contains("regressed"),
            "{text}"
        );
        assert_eq!(colour, theme::negative());
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = window(
                ui.ctx(),
                &mut open,
                &mut profiler,
                &solver,
                &mut note,
                &mut bench,
            );
        });
        output.textures_delta.clear();
    }

    #[test]
    fn the_sparkline_accepts_empty_and_short_series() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            sparkline(ui, &[], 16.0, false);
            sparkline(ui, &[1.0], 16.0, false);
            sparkline(ui, &[1.0, 2.0, 3.0], 16.0, true);
        });
        output.textures_delta.clear();
    }

    #[test]
    fn the_solver_summary_shows_the_new_memory_numbers() {
        let info = SolverInfo {
            grid: [128, 128, 128],
            threads: 1,
            gpu: true,
            bytes_per_cell: 85.7,
            substeps: 4,
            peak_velocity: 12.5,
            cfl: 0.4,
        };
        let rows = solver_rows(&info);
        assert_eq!(rows.len(), 7);
        assert_eq!(rows[0].value, "128 × 128 × 128");
        assert_eq!(rows[1].value, "1 (GPU queue)");
        assert_eq!(rows[2].value, "85.7 B/cell");
        assert_eq!(rows[3].value, "10.7 GB");
        assert_eq!(rows[4].value, "4");
        assert_eq!(rows[5].value, "12.500 m/s");
        assert_eq!(rows[6].value, "0.400");
        for row in &rows {
            assert!(icons::has(row.icon), "{} is not an Octicon", row.icon);
        }
        assert_eq!(memory_512_bytes(0.0), None);
        let cpu = SolverInfo {
            grid: [64, 64, 64],
            threads: 4,
            gpu: false,
            bytes_per_cell: 0.0,
            substeps: 0,
            peak_velocity: 0.0,
            cfl: 0.0,
        };
        let rows = solver_rows(&cpu);
        assert_eq!(rows[2].value, "—");
        assert_eq!(rows[3].value, "—");
    }
}
