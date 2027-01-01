//! The window: menubar, the four panels, the dividers and the status bar.
//!
//! The layout is the EmberGen one: the node graph and the node info on the
//! left, the viewport on the right, the timeline editor across the bottom and
//! the status bar at the very bottom. Panel sizes come from
//! [`crate::layout::Layout`], which the settings file keeps.

use egui::{Rect, RichText, Ui, pos2, vec2};

use crate::app::{AppError, DrawOut, InfoTab, State, ViewMode, ViewportTab};
use crate::layout::Pane;
use crate::menu::{menu_bar, menu_dialog};
use openember_ui::{controls, primitives, theme};

impl State {
    pub(crate) fn draw_ui(&mut self, ui: &mut egui::Ui) -> DrawOut {
        if self.workbench {
            return self.draw_workbench(ui);
        }
        // Poll a running benchmark even while the Performance window is closed.
        self.bench.poll();
        // A capture can keep the Preferences window open even after a project
        // load has rearranged the panels.
        if std::env::var("OPENEMBER_PREFERENCES").is_ok() {
            self.preferences_ui.open = true;
        }
        let adapter_name = self.adapter_name.clone();
        // The status figures are read before the fields are borrowed one by one.
        let cells = self.grid.cell_count() as u64;
        let grid = self.grid;
        let substeps = self.solver.last_substeps();
        let peak_velocity = self.solver.last_peak_velocity();
        let cfl_reached = self.solver.last_cfl();
        let profiler_solver = crate::profiler_panel::SolverInfo {
            grid: self.grid.size,
            threads: self.solver.threads(),
            gpu: !self.cpu_mode,
            bytes_per_cell: self.solver.bytes_per_cell(),
            substeps,
            peak_velocity,
            cfl: cfl_reached,
        };
        let statistics_live = crate::statistics::Live {
            step_ms: self.ui.step_ms,
            max_step_ms: self.ui.max_step_ms,
            frame_ms: self.ui.frame_ms,
            cells_per_s: self.ui.cells_per_s,
            grid: self.grid.size,
            threads: self.solver.threads(),
            substeps,
            peak_velocity,
            cfl: cfl_reached,
            adapter: adapter_name.clone(),
            gpu: !self.cpu_mode,
        };
        let facts = crate::layout::StatusFacts {
            vram_used: Some(self.grid_memory_bytes()),
            vram_total: None,
            gpu_percent: None,
            sim_ms: (self.ui.step_ms > 0.0).then_some(self.ui.step_ms),
            render_ms: (self.stats.render_ms() > 0.0).then_some(self.stats.render_ms()),
            ui_fps: (self.ui.frame_ms > 0.0).then_some(1000.0 / self.ui.frame_ms),
            particles: Some(self.particle_count),
        };
        let stats_rows: Vec<String> = if self.show_stats {
            crate::stats_overlay::lines(
                &self.stats,
                &self.adaptive,
                crate::stats_overlay::Scene {
                    grid: self.grid.size[0],
                    picked: self.picked_resolution.size(),
                    particles: self.particle_count,
                    gpu_bytes: cells * 4 * 6,
                    slabs: self.solver.inject_plan().0,
                    slab_bytes: self.solver.inject_plan().1,
                },
            )
        } else {
            Vec::new()
        };
        let theme = self.theme;
        let menu = &mut self.menu;
        let ui_state = &mut self.ui;
        let document = &mut self.document;
        let pass = &mut self.pass;
        let export = &mut self.export;
        let variations = &mut self.variations;
        let queue_ui = &mut self.queue_ui;
        let project_manager = &mut self.project_manager;
        let recents = &mut self.recents;
        let start_state = &mut self.start_state;
        let selected_node = &mut self.selected_node;
        let canvas = &mut self.canvas;
        let mode = &mut self.mode;
        let needs_fit = std::mem::take(&mut self.canvas_needs_fit);
        let fit_request = &mut self.canvas_needs_fit;
        let timeline_ui = &mut self.timeline_ui;
        let default_project_folder = self
            .library
            .settings
            .preferences
            .default_project_folder
            .clone();
        let library = &mut self.library;
        let view_menu_open = self.view_menu_open;
        let graph_tree_open = &mut self.graph_tree_open;
        let graph_tree = &mut self.graph_tree;
        let graph_search = &mut self.graph_search;
        let graph_message = &mut self.graph_message;
        let details_search = &mut self.details_search;
        let details_key_filter = &mut self.details_key_filter;
        let details_menu_force = &mut self.details_menu_force;
        let row_overrides = &mut self.row_overrides;
        let graph_area = &mut self.graph_area;
        let graph_search_focus = &mut self.graph_search_focus;
        let details_search_focus = &mut self.details_search_focus;
        let palette = &mut self.palette;
        let palette_keys = self.keys.clone();
        let shortcuts = &mut self.shortcuts;
        let mut shortcuts_open = shortcuts.open;
        let preferences_ui = &mut self.preferences_ui;
        let mut preferences_open = preferences_ui.open;
        let keys = &self.keys;
        let layout = &mut self.layout;
        let info_tab = &mut self.info_tab;
        let viewport_tab = &mut self.viewport_tab;
        let preview = &mut self.preview;
        let statistics_open = &mut self.statistics_open;
        let profiler = &mut self.profiler;
        let profiler_panel_open = &mut self.profiler_panel_open;
        let profiler_note = &mut self.profiler_note;
        let bench = &mut self.bench;
        let mut render_settings_open = self.render_settings_open;
        let mut queue_open = queue_ui.open;
        let mut layout_changed = false;
        let mut preferences_changed = false;
        let mut ui_output = openember_ui::UiOutput::default();
        let graph_rect = &mut self.graph_rect;

        egui::Panel::top("openember_menu")
            .frame(
                egui::Frame::new()
                    .fill(theme::surface())
                    .stroke(egui::Stroke::new(1.0, theme::line())),
            )
            .show(ui, |ui| {
                menu_bar(
                    ui,
                    menu,
                    &mut library.open,
                    &mut shortcuts_open,
                    &mut preferences_open,
                    statistics_open,
                    &mut render_settings_open,
                    &mut queue_open,
                    &mut variations.open,
                    keys,
                    &default_project_folder,
                );
            });
        if self.cpu_mode
            && let Some(message) = self.cpu_notice.clone()
        {
            crate::status_bar::cpu_notice(ui, &message);
        }
        crate::status_bar::bar(ui, &facts);

        let body = ui.available_rect_before_wrap();
        if body.width() < 4.0 || body.height() < 4.0 {
            return DrawOut::default();
        }
        let _ = ui.allocate_rect(body, egui::Sense::hover());
        let frame = layout.frame(body);
        let graph_pane = layout.pane_rect(&frame, Pane::Graph);
        let info_pane = layout.pane_rect(&frame, Pane::NodeInfo);
        let viewport_pane = layout.pane_rect(&frame, Pane::Viewport);
        let timeline_pane = layout.pane_rect(&frame, Pane::Timeline);

        // A divider drag moves one split. The rects are worked out again on the
        // next frame, so the panels follow the pointer.
        if frame.graph.width() > 1.0 && frame.info.height() > 1.0 {
            let column =
                Rect::from_min_max(frame.graph.min, pos2(frame.graph.max.x, frame.info.max.y));
            let strip = Rect::from_min_max(
                pos2(
                    column.min.x,
                    frame.graph.max.y - crate::layout::HANDLE * 0.5,
                ),
                pos2(
                    column.max.x,
                    frame.graph.max.y + crate::layout::HANDLE * 0.5,
                ),
            );
            layout_changed |= vertical_divider(ui, strip, "openember_split_rows", |dy| {
                layout.drag_rows(column, dy)
            });
        }
        if frame.graph.height() > 1.0 && frame.viewport.width() > 1.0 {
            let column = frame.graph.width() + crate::layout::HANDLE;
            let strip = Rect::from_min_max(
                pos2(frame.graph.max.x - crate::layout::HANDLE * 0.5, body.min.y),
                pos2(
                    frame.graph.max.x + crate::layout::HANDLE * 0.5,
                    frame.timeline.min.y,
                ),
            );
            let _ = column;
            layout_changed |= horizontal_divider(ui, strip, "openember_split_columns", |dx| {
                layout.drag_columns(
                    Rect::from_min_max(body.min, pos2(body.max.x, frame.timeline.min.y)),
                    dx,
                )
            });
        }
        if frame.timeline.height() > 1.0 {
            let strip = Rect::from_min_max(
                pos2(
                    body.min.x,
                    frame.timeline.min.y - crate::layout::HANDLE * 0.5,
                ),
                pos2(
                    body.max.x,
                    frame.timeline.min.y + crate::layout::HANDLE * 0.5,
                ),
            );
            layout_changed |= vertical_divider(ui, strip, "openember_split_timeline", |dy| {
                layout.drag_timeline(body, -dy)
            });
        }

        // The hairlines between the panels.
        let ink = egui::Stroke::new(1.0, theme::line());
        if frame.graph.width() > 1.0 {
            ui.painter().vline(frame.graph.max.x, body.y_range(), ink);
        }
        if frame.graph.height() > 1.0 && frame.info.height() > 1.0 {
            ui.painter()
                .hline(frame.graph.x_range(), frame.info.min.y, ink);
        }
        if frame.timeline.height() > 1.0 && frame.timeline.min.y > body.min.y {
            ui.painter()
                .hline(body.x_range(), frame.timeline.min.y, ink);
        }

        // The node graph.
        let mut graph_changed = false;
        if graph_pane.width() > 1.0 && graph_pane.height() > 1.0 {
            ui.painter()
                .rect_filled(graph_pane, 0.0, theme::surface_2());
            let (head, rest) = split_header(graph_pane);
            if panel_header(ui, head, "Node Graph", Pane::Graph, layout) {
                layout_changed = true;
            }
            // The tools of the graph, in the order EmberGen puts them.
            let (tools, below) = split_header(rest);
            let mut tools_ui = child(ui, tools);
            let mut tree_open = *graph_tree_open;
            crate::graph_toolbar::bar(
                &mut tools_ui,
                crate::graph_toolbar::Bar {
                    canvas,
                    document,
                    area: below,
                    tree_open: &mut tree_open,
                    search: graph_search,
                    message: graph_message,
                    focus_search: *graph_search_focus,
                    minimap_open: &mut library.settings.preferences.show_minimap,
                    preferences_changed: &mut preferences_changed,
                },
            );
            *graph_search_focus = false;
            *graph_tree_open = tree_open;

            // The node tree on the left, the canvas beside it.
            let canvas_rect = if tree_open {
                let edge = below.min.x + 150.0;
                let tree_rect = Rect::from_min_max(below.min, pos2(edge, below.max.y));
                let mut tree_ui = child(ui, tree_rect);
                crate::graph_toolbar::tree(&mut tree_ui, canvas, document, below, &mut *graph_tree);
                ui.painter()
                    .vline(edge, below.y_range(), egui::Stroke::new(1.0, theme::line()));
                Rect::from_min_max(pos2(edge + 1.0, below.min.y), below.max)
            } else {
                below
            };

            let mut child = child(ui, canvas_rect);
            canvas.show(&mut child, canvas_rect, document);
            if let Some(id) = canvas.selected() {
                *selected_node = Some(id);
            }
            // The graph is framed once, and again whenever the panel changes
            // size, so a dragged divider never leaves a node outside the view.
            if needs_fit || std::mem::take(fit_request) || *graph_rect != Some(canvas_rect) {
                canvas.fit(canvas_rect, &document.graph);
                *graph_rect = Some(canvas_rect);
            }
            *graph_area = canvas_rect;
            // The map sits on top of the canvas, in its corner.
            if library.settings.preferences.show_minimap {
                crate::graph_toolbar::minimap(ui, canvas, document, canvas_rect);
            }
        }

        // The node info.
        if info_pane.width() > 1.0 && info_pane.height() > 1.0 {
            ui.painter().rect_filled(info_pane, 0.0, theme::surface());
            let (head, after_head) = split_header(info_pane);
            if panel_header(ui, head, "Node Info", Pane::NodeInfo, layout) {
                layout_changed = true;
            }
            let tabs_h = primitives::toolbar_h().min(after_head.height());
            let tabs = Rect::from_min_size(after_head.min, vec2(after_head.width(), tabs_h));
            let rows = Rect::from_min_max(pos2(after_head.min.x, tabs.max.y), after_head.max);
            let mut tab_ui = child(ui, tabs);
            let previous_tabs = openember_ui::details::tab_labels(ui.ctx());
            let row_selected = openember_ui::details::selected(ui.ctx());
            let mut scope_action: Option<(
                crate::node_details::RowAction,
                crate::node_details::Scope,
            )> = None;
            let labels: Vec<&str> = InfoTab::ALL.iter().map(|tab| tab.label()).collect();
            let mut selected = match *info_tab {
                InfoTab::Properties => 0,
                InfoTab::Stats => 1,
            };
            let icon_side = 12.0f32.max(theme::FONT_SMALL).max(12.0 + theme::SPACE_8);
            let icons_w = icon_side * 2.0 + theme::SPACE_4;
            let gap = theme::SPACE_8;
            let avail = tab_ui.available_width().max(1.0);
            let max_trailing = (avail - (theme::FONT_LABEL + theme::SPACE_8 * 4.0) - gap).max(0.0);
            let filter_desired = (avail * 0.32).clamp(
                theme::FONT_LABEL * 6.0 + theme::SPACE_8 * 5.0,
                theme::FONT_LABEL * 11.0 + theme::SPACE_8 * 4.0,
            );
            let desired = filter_desired + theme::SPACE_4 + icons_w;
            let trailing = desired.min(max_trailing);
            let changed = controls::tabs_with_trailing(
                &mut tab_ui,
                &labels,
                &mut selected,
                true,
                trailing,
                |ui| {
                    let room = ui.available_width().max(0.0);
                    let filter_w = (room - icons_w - theme::SPACE_4).max(0.0);
                    if filter_w >= theme::FONT_LABEL * 4.0 + theme::SPACE_8 * 2.0 {
                        let mut field_ui = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(Rect::from_min_size(
                                    ui.cursor().min,
                                    vec2(filter_w, tabs_h),
                                ))
                                .layout(egui::Layout::left_to_right(egui::Align::Center)),
                        );
                        let field =
                            controls::filter_field(&mut field_ui, details_search, "filter rows");
                        if *details_search_focus {
                            field.request_focus();
                            *details_search_focus = false;
                        }
                        ui.add_space(filter_w + theme::SPACE_4);
                    }
                    let menu = openember_ui::icons::icon_button(
                        ui,
                        "ellipsis",
                        12.0,
                        theme::muted(),
                        "reset or randomize this row, this tab or every tab",
                    );
                    let popup = egui::Popup::menu(&menu);
                    if *details_menu_force {
                        egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&menu));
                        *details_menu_force = false;
                    }
                    popup.show(|ui| {
                        use crate::node_details::{RowAction, Scope};
                        for (label, scope) in [
                            ("Reset this row", Scope::Row),
                            ("Reset this tab", Scope::Tab),
                            ("Reset every tab", Scope::All),
                        ] {
                            if ui.button(label).clicked() {
                                scope_action = Some((RowAction::Reset, scope));
                                ui.close();
                            }
                        }
                        ui.separator();
                        for (label, scope) in [
                            ("Randomize this row", Scope::Row),
                            ("Randomize this tab", Scope::Tab),
                            ("Randomize every tab", Scope::All),
                        ] {
                            if ui.button(label).clicked() {
                                scope_action = Some((RowAction::Randomize, scope));
                                ui.close();
                            }
                        }
                    });
                    let active = *details_key_filter != openember_ui::details::KeyFilter::All;
                    let colour = if active {
                        theme::accent()
                    } else {
                        theme::muted()
                    };
                    let key = openember_ui::icons::icon_button(
                        ui,
                        "key",
                        12.0,
                        colour,
                        details_key_filter.label(),
                    );
                    egui::Popup::menu(&key).show(|ui| {
                        for choice in openember_ui::details::KeyFilter::ALL {
                            if ui
                                .selectable_label(*details_key_filter == choice, choice.label())
                                .clicked()
                            {
                                *details_key_filter = choice;
                                ui.close();
                            }
                        }
                    });
                },
            );
            if changed && let Some(tab) = InfoTab::ALL.get(selected) {
                *info_tab = *tab;
            }
            let mut child = child(ui, rows);
            // The rows read the filter and the override states from here.
            let keyed = crate::graph_panel::keyed_labels(document);
            let modulated = selected_node
                .map(|id| crate::node_details::modulated_labels(&document.graph, id))
                .unwrap_or_default();
            openember_ui::details::set(
                ui.ctx(),
                crate::node_details::Filter {
                    query: details_search.clone(),
                    key_filter: *details_key_filter,
                },
                &keyed,
                &modulated,
                row_overrides,
            );
            match info_tab {
                InfoTab::Properties => {
                    // The selected node comes first, with its tab strip, then
                    // the scene groups. A filter that is set hides the groups,
                    // since their controls carry no name to match.
                    let has_node = selected_node
                        .and_then(|id| document.graph.node(id))
                        .is_some();
                    if has_node {
                        crate::graph_panel::inspector(
                            &mut child,
                            document,
                            theme,
                            selected_node,
                            ui_state,
                            grid,
                            ui_state.gpu_budget,
                        );
                        child.separator();
                    }
                    if details_search.trim().is_empty() {
                        openember_ui::node_info(&mut child, ui_state);
                        if !has_node {
                            child.separator();
                        }
                    }
                    // A click on a row's chip moves that row's state on, and a
                    // pick in its menu resets the row or randomizes it. Every
                    // value change is one undo step.
                    if let Some((label, action)) = openember_ui::details::take_action(ui.ctx()) {
                        let before = document.clone();
                        let changed = crate::node_details::apply_row(
                            action,
                            &label,
                            row_overrides,
                            document,
                            ui_state,
                        );
                        if changed && canvas.push_document(before, document) {
                            graph_changed = true;
                        }
                    }
                    if let Some((action, scope)) = scope_action {
                        use crate::node_details::Scope;
                        let before = document.clone();
                        let fallback: Vec<String> = selected_node
                            .and_then(|id| document.graph.node(id))
                            .map(|node| {
                                crate::palette::node_rows(&node.kind)
                                    .into_iter()
                                    .map(|(_, label)| label.to_string())
                                    .collect()
                            })
                            .unwrap_or_default();
                        let labels = if scope == Scope::Tab && previous_tabs.is_empty() {
                            fallback
                        } else {
                            previous_tabs.clone()
                        };
                        let selected = row_selected
                            .clone()
                            .or_else(|| openember_ui::details::selected(ui.ctx()));
                        let changed = crate::node_details::apply_scope(
                            action,
                            scope,
                            selected.as_deref(),
                            &labels,
                            row_overrides,
                            document,
                            ui_state,
                        );
                        if changed > 0 && canvas.push_document(before, document) {
                            graph_changed = true;
                        }
                    }
                }
                InfoTab::Stats => {
                    child.add_space(4.0);
                    for line in &stats_rows {
                        child.label(
                            RichText::new(line)
                                .size(theme::FONT_SMALL)
                                .color(theme::muted()),
                        );
                    }
                    if stats_rows.is_empty() {
                        child.label(
                            RichText::new("press F1 to measure the frame")
                                .size(theme::FONT_SMALL)
                                .color(theme::faint()),
                        );
                    }
                    child.add_space(4.0);
                    child.label(
                        RichText::new(format!("GPU: {adapter_name}"))
                            .size(theme::FONT_SMALL)
                            .color(theme::muted()),
                    );
                }
            }
        }

        if let Some(row) = openember_ui::details::take_selected(ui.ctx()) {
            self.selected_row = Some(row);
        }

        // The viewport, with its tab row.
        let mut pass_changed = false;
        let mut manager_action = None;
        if viewport_pane.width() > 1.0 && viewport_pane.height() > 1.0 {
            let (head, rest) = split_header(viewport_pane);
            ui.painter().rect_filled(head, 0.0, theme::surface());
            let mut head_ui = child(ui, head);
            head_ui.horizontal(|ui| {
                ui.add_space(6.0);
                if *viewport_tab == ViewportTab::Scene {
                    view_button(ui, &mut library.settings.view, keys, view_menu_open);
                    ui.add_space(10.0);
                }
                viewport_tabs(ui, viewport_tab, &mut library.open, &mut *export, document);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(6.0);
                    if move_icon(ui) {
                        layout.move_pane_on(Pane::Viewport);
                        layout_changed = true;
                    }
                    if handle_icon(ui) {
                        layout.maximized = if layout.maximized == Some(Pane::Viewport) {
                            None
                        } else {
                            Some(Pane::Viewport)
                        };
                        layout_changed = true;
                    }
                });
            });
            ui.painter().hline(
                rest.x_range(),
                head.max.y,
                egui::Stroke::new(1.0, theme::line()),
            );
            ui_output.viewport = rest;
            if *mode == ViewMode::Viewport {
                pass_changed = crate::viewport_bar::bar(ui, rest, pass);
                let domain_names: Vec<String> = document
                    .graph
                    .domains()
                    .into_iter()
                    .map(|domain| domain.name)
                    .collect();
                crate::viewport_bar::domain_bar(ui, rest, &domain_names, &mut ui_state.domain_view);
                // The Render tab: one small dropdown per pass, so a pass shows
                // Combined, Motion Vector, Six Point or Data.
                if *viewport_tab == ViewportTab::Render {
                    // The passes a run writes: the scene's own list, or the five
                    // standard ones when the scene keeps only the beauty pass.
                    let mut layers = document.graph.export_layers();
                    if layers.len() < 2 {
                        layers = vec!["beauty", "density", "temperature", "velocity", "pressure"];
                    }
                    pass_changed |= crate::render_tab::panel(
                        ui,
                        rest,
                        &mut library.settings.view,
                        &layers,
                        pass,
                    );
                }
                let kind = crate::pass_kind::kind_for(&library.settings.view, pass.name());
                crate::viewport_bar::corner_kind(ui, rest, *pass, Some(kind), "");
                if ui.input(|input| input.key_pressed(egui::Key::F1)) {
                    self.show_stats = !self.show_stats;
                }
                if !stats_rows.is_empty() {
                    crate::stats_overlay::chip(ui, rest, &stats_rows);
                }
                if crate::viewport_bar::library_button(ui, rest) {
                    library.open = true;
                }
                let aspect = (rest.width() / rest.height().max(1.0)).max(0.1);
                let ask = crate::camera_bar::bar(ui, rest, ui_state.auto_orbit, keys);
                if ask.frame {
                    ui_state.zoom = crate::camera::frame_zoom(self.grid, aspect);
                }
                if let Some(orbit) = ask.orbit {
                    ui_state.auto_orbit = orbit;
                }
                if ask.turntable {
                    self.turntable_requested = true;
                }
                if let Some(button) = ask.view {
                    let (yaw, pitch, zoom) =
                        crate::camera::view(button, ui_state.resolution.grid(), aspect);
                    ui_state.yaw = yaw;
                    ui_state.pitch = pitch;
                    ui_state.zoom = zoom;
                }
                if *viewport_tab == ViewportTab::Scene {
                    // The quality the render uses, in the corner of the view.
                    crate::scene_view::quality_chip(ui, rest, &library.settings.view);
                }
                if viewport_tab.panel() {
                    tab_panel(
                        ui,
                        rest,
                        viewport_tab,
                        document,
                        ui_state.frame,
                        export.size(),
                        preview,
                    );
                }
            }
        }

        // The start card, until a project is opened.
        if *start_state && *mode == ViewMode::Viewport {
            let asked = crate::start_state::card(
                ui,
                viewport_pane,
                recents,
                &mut project_manager.open,
                start_state,
            );
            manager_action = manager_action.or(asked);
        }

        // The timeline editor across the bottom.
        let mut timeline_actions = Vec::new();
        let turntable_requested = self.turntable_requested;
        self.turntable_requested = false;
        if timeline_pane.width() > 1.0 && timeline_pane.height() > 1.0 {
            ui.painter()
                .rect_filled(timeline_pane, 0.0, theme::surface());
            let mut move_ui = child(
                ui,
                Rect::from_min_size(timeline_pane.min + vec2(4.0, 4.0), vec2(18.0, 18.0)),
            );
            if move_icon(&mut move_ui) {
                layout.move_pane_on(Pane::Timeline);
                layout_changed = true;
            }
            let keyed_paths: &[&'static str] = match selected_node {
                Some(id) => document
                    .graph
                    .node(*id)
                    .map(|node| crate::keyed_params::paths_for(&node.kind))
                    .unwrap_or(&[]),
                None => &[],
            };
            let notes = midi_notes(document);
            // The camera group comes first, then one group per node.
            let mut groups: Vec<(String, Vec<&'static str>)> = Vec::new();
            groups.push((
                "Camera".to_string(),
                openember_graph::camera_keys::CAMERA
                    .iter()
                    .map(|(path, _)| *path)
                    .collect(),
            ));
            for node in document.graph.nodes() {
                let paths = crate::keyed_params::paths_for(&node.kind);
                if !paths.is_empty() {
                    groups.push((node.name.clone(), paths.to_vec()));
                }
            }
            let mut child = child(ui, timeline_pane);
            timeline_actions = crate::timeline_bar::editor(
                &mut child,
                timeline_pane,
                &mut document.timeline,
                ui_state.frame,
                ui_state.playing,
                timeline_ui,
                &groups,
                crate::timeline_bar::Rail {
                    selected: keyed_paths,
                    notes: &notes,
                },
                keys,
            );
            if turntable_requested {
                timeline_actions.push(crate::timeline_bar::Action::Turntable);
            }
            if timeline_actions.contains(&crate::timeline_bar::Action::Maximize) {
                layout.maximized = if layout.maximized == Some(Pane::Timeline) {
                    None
                } else {
                    Some(Pane::Timeline)
                };
                layout_changed = true;
                timeline_actions.retain(|action| *action != crate::timeline_bar::Action::Maximize);
            }
        }

        // The floating windows.
        if let Some(request) = ui.ctx().data_mut(|data| {
            data.remove_temp::<u64>(egui::Id::unique(crate::emitter_panel::CURVE_REQUEST_KEY))
        }) {
            timeline_ui.curve_emitter = Some(request);
            timeline_ui.curve_emitter_mode = true;
            timeline_ui.curve_open = true;
        }
        let mut curve_open = timeline_ui.curve_open;
        let curve_changed = crate::curve_editor::window(
            ui,
            &mut curve_open,
            document,
            ui_state.frame as u32,
            timeline_ui,
            *selected_node,
        );
        timeline_ui.curve_open = curve_open;
        export.sync_pass_kinds(&library.settings.view);
        let base_settings = export.settings().clone();
        let export_changed = export.show(ui, document);
        let variation_outcome = variations.show(ui, document, &base_settings, queue_ui);
        let variations_changed = variation_outcome.changed;
        if let Some(row) = variation_outcome.apply {
            let before = document.clone();
            let mut after = row.apply(document);
            after.variation_plan = before.variation_plan.clone();
            *document = after;
            if canvas.push_document(before, document) {
                graph_changed = true;
            }
        }
        // The Project manager: recent .ember projects and .json scenes.
        library.prepare(ui.ctx());
        manager_action = manager_action.or(project_manager.show(ui, recents));
        let library_actions = crate::library_view::window(ui, library);
        shortcuts.open |= shortcuts_open;
        preferences_ui.open |= preferences_open;
        let keys_changed = crate::shortcuts::window(ui.ctx(), shortcuts, &mut self.keys);
        crate::shortcuts::help_window(ui.ctx(), &mut self.hotkeys, &self.keys);
        preferences_changed |=
            crate::preferences::window(ui.ctx(), preferences_ui, &mut library.settings.preferences);
        crate::statistics::window(ui.ctx(), statistics_open, &statistics_live);
        if let Some(message) = crate::profiler_panel::window(
            ui.ctx(),
            profiler_panel_open,
            profiler,
            &profiler_solver,
            profiler_note,
            bench,
        ) {
            menu.message = Some(message);
        }
        self.render_settings_open |= render_settings_open;
        let render_settings_open = &mut self.render_settings_open;
        let project_root = crate::mesh_root::root_for(self.document_path.as_deref());
        crate::render_settings_panel::window(
            ui.ctx(),
            render_settings_open,
            self.render_settings_scroll,
            document,
            &mut ui_state.look,
            &project_root,
        );
        queue_ui.open |= queue_open;
        let current_project = self.document_path.clone();
        queue_ui.show(ui.ctx(), current_project.as_deref());
        menu_dialog(ui.ctx(), menu);
        // The palettes sit over everything else.
        self.tracker.set_states(row_overrides);
        let palette_action = crate::palette::window(
            ui.ctx(),
            palette,
            &palette_keys,
            &*document,
            *selected_node,
            &library.library,
            &library.settings,
            &*recents,
        );
        if layout_changed {
            self.save_layout();
        }
        ui_output.step = false;
        let _ = graph_changed;
        graph_changed |= false;

        DrawOut {
            ui_output,
            timeline_actions,
            library_actions,
            pass_changed,
            graph_changed: graph_changed || export_changed || variations_changed,
            keys_changed,
            preferences_changed,
            palette_action,
            manager_action,
            curve_changed,
        }
    }

    /// Does what a palette picked: runs a command, jumps to a row, or opens a
    /// preset.
    pub(crate) fn run_palette(&mut self, action: crate::palette::Action) {
        use crate::palette::Action;
        match action {
            Action::Run(command) => {
                self.library.settings.touch_command(command.id());
                self.library.save_settings();
                self.run_shortcut(command);
            }
            Action::Jump { node, label } => {
                self.mode = ViewMode::Graph;
                self.canvas.selection = vec![node];
                self.selected_node = Some(node);
                self.info_tab = InfoTab::Properties;
                self.details_search = label.clone();
                self.details_key_filter = openember_ui::details::KeyFilter::All;
                self.details_search_focus = true;
                openember_ui::details::focus_row(&self.egui_ctx, &label);
                let name = self
                    .document
                    .graph
                    .node(node)
                    .map(|node| node.name.clone())
                    .unwrap_or_default();
                self.menu.message = Some(format!("{name}: {label}"));
            }
            Action::Preset(id) => match self.open_library_preset(&id) {
                Ok(line) => {
                    self.menu.message = Some(line);
                    self.canvas_needs_fit = true;
                }
                Err(error) => self.palette.message = Some(error),
            },
            Action::Project(path) => {
                self.apply_manager_action(crate::project_manager::Action::OpenProject(path));
            }
        }
    }

    pub(crate) fn apply_draw(&mut self, out: DrawOut) -> Result<(), AppError> {
        self.timing.tick_frame();
        let DrawOut {
            ui_output,
            timeline_actions,
            library_actions,
            pass_changed,
            graph_changed,
            keys_changed,
            preferences_changed,
            palette_action,
            manager_action,
            curve_changed,
        } = out;
        if let Some(action) = palette_action {
            self.run_palette(action);
        }
        if let Some(action) = manager_action {
            self.apply_manager_action(action);
        }
        if keys_changed {
            self.save_keys();
        }
        if preferences_changed {
            self.library.save_settings();
            self.apply_preferences();
        }
        // A click on Reload in the import panel re-reads both files, so the
        // panel shows the new triangle count or the new error on this frame.
        if crate::import_files::take_reload(&mut self.document) {
            let root = crate::mesh_root::root_for(self.document_path.as_deref());
            crate::import_files::load_all(&mut self.document, &root);
            self.graph_dirty = true;
        }
        if pass_changed {
            self.document.graph.set_render_pass(self.pass.name());
        }
        self.apply_timeline_actions(timeline_actions);
        if curve_changed {
            self.apply_keys();
            self.mark_interacting();
        }
        self.apply_library_actions(library_actions);
        self.library_save_dialog();

        self.graph_dirty |= self.canvas.edited || graph_changed;

        if let Some(action) = self.menu.pending.take() {
            self.menu.message = Some(match self.handle_menu(action) {
                Ok(message) => message,
                Err(message) => message,
            });
        }

        self.handle_shortcuts();

        if self.mode == ViewMode::Viewport && self.graph_dirty {
            // Back from the canvas: rebuild the solver from the edited graph.
            self.graph_dirty = false;
            if let Err(error) = self.apply_graph() {
                self.menu.message = Some(error);
            }
        }
        if self.ui.preset != self.applied_preset {
            self.rebuild()?;
        } else if self.ui.resolution != self.applied_resolution {
            self.resize_grid()?;
        }
        // A transport Step or a switch to Play stops a scrub that is still in
        // flight, so the click is never swallowed by an old target.
        if ui_output.step || self.ui.playing {
            self.cancel_seek();
        }
        // A scrub writes the starting frame's keys once, like the old blocking
        // seek did; the frames it pauses on do not re-apply keys mid-scrub.
        if self.seek_job.as_ref().is_none_or(|job| job.needs_keys()) {
            self.apply_keys();
        }
        if self.seek_job.is_some() {
            self.advance_seek(crate::stepping::SEEK_FRAME_BUDGET);
        } else if self.ui.playing {
            if crate::timeline_seek::next_frame(self.ui.frame, &self.document.timeline).is_some() {
                self.step_once()?;
            } else {
                self.ui.playing = false;
            }
        } else if ui_output.step {
            self.step_once()?;
        }
        self.sync_simulation_node();
        self.publish_timing();
        self.maybe_autosave();
        Ok(())
    }

    /// Writes the split sizes into the settings file.
    pub(crate) fn save_layout(&mut self) {
        self.library.settings.splits = self.layout.to_settings();
        self.library.save_settings();
    }

    /// Writes the resolution and the substeps into the Simulation node, so a
    /// saved scene carries the numbers the panel shows.
    pub(crate) fn sync_simulation_node(&mut self) {
        let cells = self.ui.resolution.size();
        let substeps = self.ui.sim.substeps;
        if self.document.graph.simulation_settings() != Some((cells, substeps)) {
            self.document.graph.set_resolution(cells);
            self.document.graph.set_substeps(substeps);
        }
    }

    /// Copies the measured timings into the panel state.
    pub(crate) fn publish_timing(&mut self) {
        self.ui.step_ms = self.timing.mean_step_ms();
        self.ui.max_step_ms = self.timing.max_step_ms();
        self.ui.frame_ms = self.timing.frame_ms();
        self.ui.cells_per_s = self.timing.cells_per_s(self.grid.cell_count() as u64);
    }

    /// One line of the measured timings, for a capture or a script.
    pub(crate) fn timing_line(&self) -> String {
        let substeps = self.ui.sim.substeps;
        let quality = openember_graph::Quality::from_settings(self.ui.resolution.size(), substeps)
            .map(|quality| quality.label().to_ascii_lowercase())
            .unwrap_or_else(|| "custom".to_string());
        format!(
            "{quality} · {}³ · {substeps} substeps · step {:.1} ms · frame {:.1} ms · {:.2} Mcell/s",
            self.grid.size[0],
            self.ui.step_ms,
            self.ui.frame_ms,
            self.ui.cells_per_s / 1.0e6
        )
    }
}

/// A child ui that draws only inside `rect`.
fn child(ui: &mut Ui, rect: Rect) -> Ui {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);
    child
}

/// The header strip of a panel and the body under it.
fn split_header(rect: Rect) -> (Rect, Rect) {
    let height = crate::layout::HEADER.min(rect.height());
    let head = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.min.y + height));
    let rest = Rect::from_min_max(pos2(rect.min.x, head.max.y), rect.max);
    (head, rest)
}

/// Draws a panel header with its fill-the-window handle. True when the handle
/// was clicked.
fn panel_header(
    ui: &mut Ui,
    rect: Rect,
    title: &str,
    pane: Pane,
    layout: &mut crate::layout::Layout,
) -> bool {
    let mut clicked = false;
    let mut child = child(ui, rect.shrink2(vec2(4.0, 0.0)));
    child.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if handle_icon(ui) {
            clicked = true;
        }
        if move_icon(ui) {
            layout.move_pane_on(pane);
            clicked = true;
        }
        ui.label(
            RichText::new(title)
                .size(theme::FONT_LABEL)
                .color(theme::text()),
        );
    });
    if clicked {
        layout.maximized = if layout.maximized == Some(pane) {
            None
        } else {
            Some(pane)
        };
    }
    clicked
}

/// The small handle at the top left of a panel. A click fills the window with
/// that panel. The icon is painted, so it shows with any font.
pub(crate) fn handle_icon(ui: &mut Ui) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(16.0, 16.0), egui::Sense::click());
    let ink = if response.hovered() {
        theme::text()
    } else {
        theme::muted()
    };
    let painter = ui.painter();
    let small = Rect::from_min_size(rect.min + vec2(4.0, 7.0), vec2(6.0, 6.0));
    let big = Rect::from_min_size(rect.min + vec2(6.0, 3.0), vec2(6.0, 9.0));
    painter.rect_stroke(
        small,
        1.0,
        egui::Stroke::new(1.0, ink),
        egui::StrokeKind::Inside,
    );
    painter.rect_stroke(
        big,
        1.0,
        egui::Stroke::new(1.0, ink),
        egui::StrokeKind::Inside,
    );
    response
        .on_hover_text("fill the window with this panel")
        .clicked()
}

/// The move icon: a click swaps this panel with the next one in the cycle.
fn move_icon(ui: &mut Ui) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(16.0, 16.0), egui::Sense::click());
    let ink = if response.hovered() {
        theme::text()
    } else {
        theme::muted()
    };
    let painter = ui.painter();
    let c = rect.center();
    let stroke = egui::Stroke::new(1.0, ink);
    painter.line_segment([c - vec2(4.5, 0.0), c + vec2(4.5, 0.0)], stroke);
    painter.line_segment([c - vec2(0.0, 4.5), c + vec2(0.0, 4.5)], stroke);
    for (tip, back) in [
        (vec2(5.5, 0.0), vec2(3.2, 1.6)),
        (vec2(-5.5, 0.0), vec2(-3.2, 1.6)),
        (vec2(0.0, 5.5), vec2(1.6, 3.2)),
        (vec2(0.0, -5.5), vec2(1.6, -3.2)),
    ] {
        painter.line_segment([c + tip, c + tip - back], stroke);
        let flip = vec2(back.y, back.x);
        painter.line_segment([c + tip, c + tip - flip], stroke);
    }
    response
        .on_hover_text("move icon: swap this panel with the next one")
        .clicked()
}

/// The tab row of the viewport: Scene, Render and Export.
fn viewport_tabs(
    ui: &mut Ui,
    tab: &mut ViewportTab,
    library_open: &mut bool,
    export: &mut crate::export_panel::ExportPanel,
    document: &mut openember_graph::Document,
) {
    let _ = library_open;
    for option in ViewportTab::ALL {
        let active = *tab == option;
        let text = RichText::new(option.label())
            .size(theme::FONT_LABEL)
            .color(if active {
                theme::text()
            } else {
                theme::muted()
            });
        let response = ui.selectable_label(active, text);
        if response.clicked() {
            *tab = option;
            if option == ViewportTab::Export {
                export.open_at(&document.timeline, document);
            }
        }
        if active {
            // A short underline marks the tab that is showing.
            let underline = Rect::from_min_max(
                pos2(response.rect.min.x, response.rect.max.y - 2.0),
                pos2(response.rect.max.x, response.rect.max.y),
            );
            ui.painter().rect_filled(underline, 0.0, theme::accent());
        }
    }
}

/// The small view button at the top left of the Scene tab, with its menu.
fn view_button(
    ui: &mut Ui,
    view: &mut openember_library::settings::ViewSettings,
    keys: &crate::shortcuts::KeyMap,
    forced: bool,
) {
    if forced {
        // A headless shot draws the same rows in an area, so the menu is
        // visible in the picture.
        let at = ui.cursor().min + vec2(0.0, 22.0);
        let mut clicked = None;
        egui::Area::new(ui.scope_id().with("openember_view_menu_shot"))
            .fixed_pos(at)
            .order(egui::Order::Foreground)
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_min_width(236.0);
                    for row in crate::scene_view::menu_rows(view) {
                        let key = crate::scene_view::row_key(keys, &row);
                        if view_row(ui, &row, &key).clicked() && row.enabled {
                            clicked = Some(row);
                        }
                    }
                });
            });
        if let Some(row) = clicked {
            crate::scene_view::click(view, &row);
        }
        return;
    }
    let button = RichText::new("▾ View")
        .size(theme::FONT_SMALL)
        .color(theme::muted());
    ui.menu_button(button, |ui| {
        ui.set_min_width(236.0);
        let rows = crate::scene_view::menu_rows(view);
        let mut clicked = None;
        for row in rows {
            let key = crate::scene_view::row_key(keys, &row);
            let response = view_row(ui, &row, &key);
            if response.clicked() && row.enabled {
                clicked = Some(row);
            }
            if !row.enabled {
                response.on_hover_text("there is no backplate in this scene yet");
            }
        }
        if let Some(row) = clicked {
            crate::scene_view::click(view, &row);
            ui.close();
        }
    });
}

/// One row of the view menu: a tick or a radio dot, the name, and the key at
/// the right in EmberGen's wording.
fn view_row(ui: &mut Ui, row: &crate::scene_view::Row, key: &str) -> egui::Response {
    let width = ui.available_width().max(220.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 20.0), egui::Sense::click());
    let hovered = response.hovered() && row.enabled;
    if hovered {
        ui.painter().rect_filled(rect, 3.0, theme::line());
    }
    let radio = matches!(
        row.field,
        crate::scene_view::Field::Tool | crate::scene_view::Field::Quality
    );
    let icon = if radio {
        if row.checked {
            Some("dot-fill")
        } else {
            Some("circle")
        }
    } else if row.checked {
        Some("check")
    } else {
        None
    };
    let colour = if !row.enabled {
        theme::faint()
    } else if row.checked || hovered {
        theme::text()
    } else {
        theme::muted()
    };
    let font = egui::FontId::proportional(theme::FONT_SMALL);
    let painter = ui.painter();
    if let Some(name) = icon {
        let icon_rect =
            egui::Rect::from_center_size(rect.left_center() + vec2(13.0, 0.0), vec2(12.0, 12.0));
        openember_ui::icons::paint_icon(
            ui.ctx(),
            painter,
            name,
            icon_rect,
            if row.enabled {
                theme::accent()
            } else {
                theme::faint()
            },
        );
    }
    let label = match row.note {
        Some(note) => format!("{} — {note}", row.label),
        None => row.label.to_string(),
    };
    painter.text(
        rect.left_center() + vec2(24.0, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        font.clone(),
        colour,
    );
    if !key.is_empty() {
        painter.text(
            rect.right_center() - vec2(6.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            key,
            egui::FontId::monospace(theme::FONT_SMALL - 1.0),
            theme::faint(),
        );
    }
    response
}

/// The small panel the Camera and Preview tabs draw over the view. The Preview
/// panel also draws the channel tiles along the bottom of the view.
#[allow(clippy::too_many_arguments)]
fn tab_panel(
    ui: &mut Ui,
    rect: Rect,
    tab: &mut ViewportTab,
    document: &openember_graph::Document,
    frame: u64,
    export_size: [u32; 2],
    preview: &mut crate::preview_channels::PreviewState,
) {
    let body = Rect::from_min_size(
        rect.min + vec2(10.0, 34.0),
        vec2(
            if *tab == ViewportTab::Camera {
                252.0
            } else {
                300.0
            },
            if *tab == ViewportTab::Camera {
                152.0
            } else {
                324.0
            },
        ),
    );
    ui.painter().rect_filled(body, 4.0, theme::surface());
    ui.painter().rect_stroke(
        body,
        4.0,
        egui::Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
    let mut child = child(ui, body);
    child.add_space(4.0);
    child.horizontal(|ui| {
        ui.add_space(6.0);
        ui.label(
            RichText::new(tab.label())
                .size(theme::FONT_LABEL)
                .color(theme::text()),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(4.0);
            if openember_ui::icons::small_icon_button(
                ui,
                "x",
                12.0,
                theme::muted(),
                "close this panel",
            )
            .clicked()
            {
                *tab = ViewportTab::Scene;
            }
        });
    });
    child.add_space(2.0);
    let row = |ui: &mut Ui, name: &str, value: String| {
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.label(
                RichText::new(name)
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(value)
                        .size(theme::FONT_SMALL)
                        .color(theme::text()),
                );
            });
        });
    };
    match *tab {
        ViewportTab::Camera => {
            let lens = crate::scene_map::scene_of(&document.graph).camera.clone();
            match lens {
                Some(camera) => {
                    row(&mut child, "fov", format!("{:.0}°", camera.fov_degrees()));
                    row(
                        &mut child,
                        "focal length",
                        format!("{:.0} mm", camera.focal_length),
                    );
                    row(&mut child, "aperture", format!("f/{:.1}", camera.aperture));
                    row(&mut child, "exposure", format!("{:+.2}", camera.exposure));
                    row(
                        &mut child,
                        "focus",
                        format!("{:.2} m", camera.focus_distance),
                    );
                    row(
                        &mut child,
                        "target",
                        format!("{:?}", document.camera.target),
                    );
                }
                None => {
                    child.label(
                        RichText::new("no Camera node in this scene")
                            .size(theme::FONT_SMALL)
                            .color(theme::faint()),
                    );
                    child.add_space(4.0);
                    child.label(
                        RichText::new("the view uses the default lens")
                            .size(theme::FONT_SMALL)
                            .color(theme::faint()),
                    );
                }
            }
        }
        ViewportTab::Preview => {
            let [width, height] = export_size;
            row(&mut child, "export size", format!("{width} × {height}"));
            row(&mut child, "frame", format!("{frame}"));
            row(
                &mut child,
                "aspect",
                format!("{:.2}", width as f32 / height.max(1) as f32),
            );
            child.add_space(4.0);
            child.horizontal(|ui| {
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Channels")
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                );
            });
            child.horizontal(|ui| {
                ui.add_space(8.0);
                ui.checkbox(&mut preview.show_density, "Density");
                ui.checkbox(&mut preview.show_temperature, "Temperature");
                ui.checkbox(&mut preview.show_velocity, "Velocity");
            });
            child.add_space(2.0);
            match &preview.tiles {
                Some(tiles) => {
                    row(
                        &mut child,
                        "max density",
                        format!("{:.3}", tiles.max_density),
                    );
                    row(
                        &mut child,
                        "max temperature",
                        format!("{:.1}", tiles.max_temperature),
                    );
                    row(
                        &mut child,
                        "max speed",
                        format!("{:.2} m/s", tiles.max_speed),
                    );
                    row(
                        &mut child,
                        "projection",
                        format!("front max along z · {} × {}", tiles.width, tiles.height),
                    );
                }
                None => {
                    child.label(
                        RichText::new("waiting for a volume read back from the solver")
                            .size(theme::FONT_SMALL)
                            .color(theme::faint()),
                    );
                }
            }
            preview_tiles(ui, rect, preview);
        }
        _ => {}
    }
}

/// The live Density, Temperature and Velocity tiles along the bottom of the
/// Preview view. Each tile is a front max projection with its name above and
/// its largest value below.
fn preview_tiles(ui: &mut Ui, rect: Rect, preview: &crate::preview_channels::PreviewState) {
    let Some(tiles) = &preview.tiles else {
        return;
    };
    let entries: [(&str, String, &Option<egui::TextureHandle>, bool); 3] = [
        (
            "Density",
            format!("max {:.3}", tiles.max_density),
            &preview.density_tex,
            preview.show_density,
        ),
        (
            "Temperature",
            format!("max {:.1}", tiles.max_temperature),
            &preview.temperature_tex,
            preview.show_temperature,
        ),
        (
            "Velocity",
            format!("max {:.2} m/s", tiles.max_speed),
            &preview.velocity_tex,
            preview.show_velocity,
        ),
    ];
    let shown: Vec<_> = entries
        .into_iter()
        .filter(|(_, _, texture, on)| *on && texture.is_some())
        .collect();
    let count = shown.len();
    if count == 0 || rect.width() < 240.0 || rect.height() < 120.0 {
        return;
    }
    let gap = 8.0;
    let margin = 12.0;
    let tile_w = ((rect.width() - margin * 2.0 - gap * (count as f32 - 1.0)) / count as f32)
        .clamp(60.0, 210.0);
    let tile_h = tile_w.min((rect.height() * 0.32).max(90.0));
    let strip = 18.0;
    let y0 = rect.max.y - tile_h - margin;
    let painter = ui.painter();
    for (index, (title, stat, texture, _)) in shown.into_iter().enumerate() {
        let x0 = rect.min.x + margin + index as f32 * (tile_w + gap);
        let tile = Rect::from_min_size(pos2(x0, y0), vec2(tile_w, tile_h));
        painter.rect_filled(tile, 4.0, theme::surface());
        if let Some(texture) = texture {
            painter.image(
                texture.id(),
                tile.shrink(1.0),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        let header = Rect::from_min_size(tile.min, vec2(tile_w, strip));
        painter.rect_filled(header, 0.0, theme::surface());
        painter.text(
            header.left_center() + vec2(6.0, 0.0),
            egui::Align2::LEFT_CENTER,
            title,
            egui::FontId::proportional(theme::FONT_SMALL),
            theme::text(),
        );
        let footer = Rect::from_min_max(pos2(tile.min.x, tile.max.y - strip), tile.max);
        painter.rect_filled(footer, 0.0, theme::surface());
        painter.text(
            footer.right_center() - vec2(6.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            stat,
            egui::FontId::proportional(theme::FONT_SMALL),
            theme::muted(),
        );
        painter.rect_stroke(
            tile,
            4.0,
            egui::Stroke::new(1.0, theme::line()),
            egui::StrokeKind::Inside,
        );
    }
}

/// A divider the pointer drags left and right. True when it moved.
fn horizontal_divider(ui: &mut Ui, rect: Rect, id: &str, mut apply: impl FnMut(f32)) -> bool {
    let response = ui.interact(rect, ui.scope_id().with(id), egui::Sense::drag());
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    if response.dragged() {
        apply(response.drag_delta().x);
        return true;
    }
    false
}

/// A divider the pointer drags up and down. True when it moved.
fn vertical_divider(ui: &mut Ui, rect: Rect, id: &str, mut apply: impl FnMut(f32)) -> bool {
    let response = ui.interact(rect, ui.scope_id().with(id), egui::Sense::drag());
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    if response.dragged() {
        apply(response.drag_delta().y);
        return true;
    }
    false
}

/// The MIDI notes of the document as (start frame, end frame, channel), for
/// the blocks above the track.
fn midi_notes(document: &openember_graph::Document) -> Vec<(u32, u32, u8)> {
    document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            openember_graph::NodeKind::MidiImport(params) if params.error.is_none() => {
                Some(params.notes.clone())
            }
            _ => None,
        })
        .map(|notes| {
            let fps = document.timeline.fps.max(1) as f32;
            notes
                .iter()
                .map(|note| {
                    let start = (note.time * fps).round() as u32;
                    let end = ((note.time + note.length) * fps).ceil() as u32;
                    (start, end.max(start + 1), note.channel)
                })
                .collect()
        })
        .unwrap_or_default()
}
