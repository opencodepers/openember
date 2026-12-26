//! The two filters of the node details panel and the override state of a row.
//!
//! The panel sets the filter and the states once a frame. Every row asks
//! [`row_visible`] before it draws, and draws [`chip`] after its value, so the
//! search box, the key filter and the three-state menu work on every row that
//! uses the shared row helpers.
//!
//! The state machine is pure, so the panel and the tests use the same code.

use std::collections::BTreeMap;

use egui::{RichText, Ui};

use crate::theme;

/// How a row gets its value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Override {
    /// No override: the node's own value.
    #[default]
    None,
    /// The timeline's keys drive the value.
    Timeline,
    /// The value the artist set stays put and wins over keys and modulation.
    Pinned,
    /// An oscillator or modulator drives the value.
    Modulated,
}

impl Override {
    /// The four states, in the order of the cycle and the context menu.
    pub const ALL: [Self; 4] = [Self::None, Self::Timeline, Self::Pinned, Self::Modulated];

    /// The name in the row's menu.
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Timeline => "Timeline",
            Self::Pinned => "Pinned",
            Self::Modulated => "Modulated",
        }
    }

    /// The Octicon drawn on the row: one icon per state, so all four are
    /// easy to tell apart at a glance.
    pub fn icon_name(self) -> &'static str {
        match self {
            Self::None => "circle",
            Self::Timeline => "diamond",
            Self::Pinned => "pin",
            Self::Modulated => "graph",
        }
    }

    /// The state after one click: none, timeline, pinned, modulated, none.
    pub fn next(self) -> Self {
        match self {
            Self::None => Self::Timeline,
            Self::Timeline => Self::Pinned,
            Self::Pinned => Self::Modulated,
            Self::Modulated => Self::None,
        }
    }

    /// 0, 1, 2 or 3.
    pub fn index(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Timeline => 1,
            Self::Pinned => 2,
            Self::Modulated => 3,
        }
    }

    /// The state of an index.
    pub fn from_index(index: u8) -> Self {
        match index {
            1 => Self::Timeline,
            2 => Self::Pinned,
            3 => Self::Modulated,
            _ => Self::None,
        }
    }

    /// True when the state reads the timeline.
    pub fn reads_timeline(self) -> bool {
        self == Self::Timeline
    }
}

/// The override state of every row, by row key.
pub type States = BTreeMap<String, Override>;

/// What a click on a row asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowAction {
    /// The next override state.
    Cycle,
    /// One of the four states picked from the context menu.
    Set(Override),
    /// Back to the default of the row, with no override state.
    Reset,
    /// A new value inside the range of the row.
    Randomize,
}

/// The key filter of the Node Details panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyFilter {
    /// Show every row, default values included.
    #[default]
    All,
    /// Hide rows that are at their default, with no key, override or driver.
    HideDefaults,
    /// Show only pinned rows.
    Pinned,
    /// Show only rows that a key or a modulator animates.
    Animated,
}

impl KeyFilter {
    /// Every choice, in menu order.
    pub const ALL: [Self; 4] = [Self::All, Self::HideDefaults, Self::Pinned, Self::Animated];

    /// The menu label.
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All rows (show defaults)",
            Self::HideDefaults => "Hide default values",
            Self::Pinned => "Pinned only",
            Self::Animated => "Animated only",
        }
    }
}

/// The filter of the panel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// Text typed in the search box.
    pub query: String,
    /// Which rows the key filter keeps.
    pub key_filter: KeyFilter,
}

impl Filter {
    /// True when a filter hides anything.
    pub fn active(&self) -> bool {
        !self.query.trim().is_empty() || self.key_filter != KeyFilter::All
    }

    /// True when a row shows by name, and the key filter allows a row with a key.
    pub fn visible(&self, label: &str, has_key: bool) -> bool {
        self.visible_row(label, has_key, false, Override::None)
    }

    /// True when a row shows: its name holds the query and the key filter
    /// keeps it. `state` is the effective override state of the row.
    pub fn visible_row(
        &self,
        label: &str,
        has_key: bool,
        modulated: bool,
        state: Override,
    ) -> bool {
        let animated = has_key || modulated || state == Override::Timeline;
        let keep = match self.key_filter {
            KeyFilter::All => true,
            KeyFilter::HideDefaults => animated || state != Override::None,
            KeyFilter::Pinned => state == Override::Pinned,
            KeyFilter::Animated => animated || state == Override::Modulated,
        };
        if !keep {
            return false;
        }
        let query = self.query.trim().to_lowercase();
        if query.is_empty() {
            return true;
        }
        label.to_lowercase().contains(&query)
    }
}

/// What the panel handed to the rows this frame.
#[derive(Clone, Debug, Default)]
struct Shared {
    filter: Filter,
    /// The rows that hold a key, by label.
    keyed: Vec<String>,
    /// The rows a modulator or oscillator drives, by label.
    modulated: Vec<String>,
    states: States,
    /// The last row the artist clicked, for the pin hotkey.
    selected: Option<String>,
    /// The row the artist clicked this frame, and what the click asked for.
    action: Option<(String, RowAction)>,
    /// A row the panel has to bring into view.
    scroll: Option<String>,
    /// Every row the panel drew this frame, in drawing order. The header's
    /// one-tab reset and randomize menu reads the rows of the last frame.
    drawn: Vec<String>,
}

fn store(ctx: &egui::Context) -> Shared {
    ctx.data(|data| data.get_temp::<Shared>(egui::Id::NULL))
        .unwrap_or_default()
}

/// Hands the filter, the keyed rows, the modulated rows and the states to the
/// rows.
pub fn set(
    ctx: &egui::Context,
    filter: Filter,
    keyed: &[String],
    modulated: &[String],
    states: &States,
) {
    let selected = store(ctx).selected;
    ctx.data_mut(|data| {
        data.insert_temp(
            egui::Id::NULL,
            Shared {
                filter,
                keyed: keyed.to_vec(),
                modulated: modulated.to_vec(),
                states: states.clone(),
                action: None,
                scroll: None,
                selected,
                drawn: Vec::new(),
            },
        )
    });
}

/// The rows of the current details tab from the last drawn frame, in order.
pub fn tab_labels(ctx: &egui::Context) -> Vec<String> {
    store(ctx).drawn
}

/// The last row the artist clicked, for the pin hotkey.
pub fn selected(ctx: &egui::Context) -> Option<String> {
    store(ctx).selected
}

/// Forgets the selected row, after the hotkey used it.
pub fn take_selected(ctx: &egui::Context) -> Option<String> {
    ctx.data_mut(|data| {
        let mut shared = data.get_temp::<Shared>(egui::Id::NULL).unwrap_or_default();
        shared.selected.take()
    })
}

/// The row the artist clicked this frame, and what the click asked for.
pub fn take_action(ctx: &egui::Context) -> Option<(String, RowAction)> {
    ctx.data_mut(|data| {
        let mut shared = data.get_temp::<Shared>(egui::Id::NULL).unwrap_or_default();
        let action = shared.action.take();
        data.insert_temp(egui::Id::NULL, shared);
        action
    })
}

/// The state of one row. An explicit state wins; a row with a key reads as
/// timeline, and a row a modulator drives reads as modulated.
pub fn state(ctx: &egui::Context, label: &str) -> Override {
    let shared = store(ctx);
    if let Some(state) = shared.states.get(label) {
        return *state;
    }
    if shared.keyed.iter().any(|keyed| keyed == label) {
        return Override::Timeline;
    }
    if shared.modulated.iter().any(|driven| driven == label) {
        return Override::Modulated;
    }
    Override::None
}

/// Asks the panel to bring one row into view on the next frame. The parameter
/// palette uses it after it picks a row.
pub fn focus_row(ctx: &egui::Context, label: &str) {
    ctx.data_mut(|data| {
        let mut shared = data.get_temp::<Shared>(egui::Id::NULL).unwrap_or_default();
        shared.scroll = Some(label.to_string());
        data.insert_temp(egui::Id::NULL, shared);
    });
}

/// Brings the row that was asked for into view. Every row calls it after it
/// draws its value.
pub fn arrived(ui: &Ui, label: &str) {
    let pending = ui
        .ctx()
        .data(|data| data.get_temp::<Shared>(egui::Id::NULL))
        .and_then(|shared| shared.scroll);
    if pending.as_deref() != Some(label) {
        return;
    }
    ui.scroll_to_rect(ui.min_rect(), Some(egui::Align::Center));
    ui.ctx().data_mut(|data| {
        let mut shared = data.get_temp::<Shared>(egui::Id::NULL).unwrap_or_default();
        shared.scroll = None;
        data.insert_temp(egui::Id::NULL, shared);
    });
}

/// True when a row draws: it holds the query, and the key filter allows it.
pub fn row_visible(ui: &Ui, label: &str) -> bool {
    let has_key;
    let is_modulated;
    let state;
    let visible;
    {
        let shared = store(ui.ctx());
        has_key = shared.keyed.iter().any(|keyed| keyed == label);
        is_modulated = shared.modulated.iter().any(|driven| driven == label);
        state = effective(&shared, label);
        visible = shared
            .filter
            .visible_row(label, has_key, is_modulated, state);
    }
    ui.ctx().data_mut(|data| {
        let mut shared = data.get_temp::<Shared>(egui::Id::NULL).unwrap_or_default();
        if !shared.drawn.iter().any(|entry| entry == label) {
            shared.drawn.push(label.to_string());
        }
        data.insert_temp(egui::Id::NULL, shared);
    });
    visible
}

/// True while a filter is set, so a panel can drop rows that carry no name,
/// such as a header.
pub fn filtering(ctx: &egui::Context) -> bool {
    store(ctx).filter.active()
}

/// Records a click on one row.
fn note(ui: &Ui, label: &str, action: RowAction) {
    ui.ctx().data_mut(|data| {
        let mut shared = data.get_temp::<Shared>(egui::Id::NULL).unwrap_or_default();
        shared.selected = Some(label.to_string());
        match action {
            RowAction::Cycle => {
                let next = effective(&shared, label).next();
                set_override(&mut shared.states, label, next);
            }
            RowAction::Set(state) => set_override(&mut shared.states, label, state),
            RowAction::Reset => {
                shared.states.remove(label);
            }
            RowAction::Randomize => {}
        }
        shared.action = Some((label.to_string(), action));
        data.insert_temp(egui::Id::NULL, shared);
    });
}

fn effective(shared: &Shared, label: &str) -> Override {
    if let Some(state) = shared.states.get(label) {
        return *state;
    }
    if shared.keyed.iter().any(|keyed| keyed == label) {
        return Override::Timeline;
    }
    if shared.modulated.iter().any(|driven| driven == label) {
        return Override::Modulated;
    }
    Override::None
}

fn set_override(states: &mut States, label: &str, state: Override) {
    if state == Override::None {
        states.remove(label);
    } else {
        states.insert(label.to_string(), state);
    }
}

/// The state choices of a row's right-click menu. Every row with a chip gets
/// this menu, so one right-click sets any of the four states.
pub fn state_menu(ui: &mut Ui, label: &str) {
    let state = state(ui.ctx(), label);
    ui.label(
        RichText::new(format!("{}: {}", label, state.label()))
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
    for each in Override::ALL {
        if ui.selectable_label(state == each, each.label()).clicked() {
            note(ui, label, RowAction::Set(each));
            ui.close();
        }
    }
    ui.separator();
    if ui.button("Reset override and value").clicked() {
        note(ui, label, RowAction::Reset);
        ui.close();
    }
    if ui.button("Randomize inside the range").clicked() {
        note(ui, label, RowAction::Randomize);
        ui.close();
    }
}

/// The small state badge at the end of a row. A click cycles the state, a
/// right-click opens the four-state menu with a one-click reset.
pub fn chip(ui: &mut Ui, label: &str) {
    let state = state(ui.ctx(), label);
    let colour = match state {
        Override::None => theme::faint(),
        Override::Timeline => theme::accent(),
        Override::Pinned => theme::notice(),
        Override::Modulated => theme::positive(),
    };
    let badge = crate::icons::small_icon_button(
        ui,
        state.icon_name(),
        12.0,
        colour,
        &format!("{}: click for {}", state.label(), state.next().label()),
    );
    if badge.clicked() {
        note(ui, label, RowAction::Cycle);
    }
    if badge.secondary_clicked() {
        ui.ctx().data_mut(|data| {
            let mut shared = data.get_temp::<Shared>(egui::Id::NULL).unwrap_or_default();
            shared.selected = Some(label.to_string());
            data.insert_temp(egui::Id::NULL, shared);
        });
    }
    badge.context_menu(|ui| state_menu(ui, label));
    // The menu of the row: back to the default, or a new value in its range.
    let response = crate::icons::small_icon_button(
        ui,
        "kebab-horizontal",
        12.0,
        theme::faint(),
        "set the state, reset this row, or randomize it inside its range",
    );
    response.context_menu(|ui| state_menu(ui, label));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_machine_cycles_and_returns_home() {
        let mut state = Override::None;
        state = state.next();
        assert_eq!(state, Override::Timeline);
        state = state.next();
        assert_eq!(state, Override::Pinned);
        state = state.next();
        assert_eq!(state, Override::Modulated);
        state = state.next();
        assert_eq!(state, Override::None);
        for option in Override::ALL {
            assert_eq!(Override::from_index(option.index()), option);
        }
        assert_eq!(Override::from_index(7), Override::None);
        assert!(Override::Timeline.reads_timeline());
        assert!(!Override::Pinned.reads_timeline());
        assert!(!Override::Modulated.reads_timeline());
    }

    #[test]
    fn the_four_states_read_apart() {
        let labels: Vec<&str> = Override::ALL.iter().map(|s| s.label()).collect();
        assert_eq!(labels, ["None", "Timeline", "Pinned", "Modulated"]);
        let icons: Vec<&str> = Override::ALL.iter().map(|s| s.icon_name()).collect();
        for (index, icon) in icons.iter().enumerate() {
            assert!(crate::icons::has(icon), "{icon} is not an octicon");
            assert!(!icons[..index].contains(icon), "{icon} is used twice");
        }
    }

    #[test]
    fn the_filters_keep_the_rows_that_match() {
        let filter = Filter::default();
        assert!(!filter.active());
        assert!(filter.visible("Exposure", false));
        let filter = Filter {
            query: " EXP ".into(),
            key_filter: KeyFilter::All,
        };
        assert!(filter.active());
        assert!(filter.visible("Exposure", false));
        assert!(!filter.visible("Bloom", false));
        let filter = Filter {
            query: String::new(),
            key_filter: KeyFilter::Animated,
        };
        assert!(filter.visible("Exposure", true));
        assert!(!filter.visible("Exposure", false));

        // The key filter options keep the right rows and leave other rows off.
        let hide = Filter {
            key_filter: KeyFilter::HideDefaults,
            ..Filter::default()
        };
        assert!(!hide.visible_row("Exposure", false, false, Override::None));
        assert!(hide.visible_row("Exposure", true, false, Override::None));
        assert!(hide.visible_row("Exposure", false, true, Override::None));
        assert!(hide.visible_row("Exposure", false, false, Override::Pinned));
        let pinned = Filter {
            key_filter: KeyFilter::Pinned,
            ..Filter::default()
        };
        assert!(pinned.visible_row("Exposure", false, false, Override::Pinned));
        assert!(!pinned.visible_row("Exposure", true, true, Override::Timeline));
        let animated = Filter {
            key_filter: KeyFilter::Animated,
            ..Filter::default()
        };
        assert!(animated.visible_row("Exposure", true, false, Override::None));
        assert!(animated.visible_row("Exposure", false, true, Override::None));
        assert!(!animated.visible_row("Exposure", false, false, Override::Pinned));
        assert!(animated.visible_row("Exposure", false, false, Override::Modulated));
    }
}
