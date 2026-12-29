//! Advection scheme names shared by the solver, the CLI and the panel.

use serde::{Deserialize, Serialize};

/// The order of the semi-Lagrangian advection step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AdvectionScheme {
    /// First-order semi-Lagrangian backtrace. The default and the path every
    /// release before MacCormack used.
    #[default]
    SemiLagrangian,
    /// Second-order MacCormack correction, limited to the local stencil so a
    /// fast-moving scene cannot overshoot into a new minimum or maximum.
    MacCormack,
    /// Classical four-stage Runge-Kutta backtrace for velocity, with every
    /// scalar sampled along the same RK4 displacement. The step is clamped to
    /// k <= 0.5 cells per substep so a large dt cannot blow it up.
    Rk4,
}

impl AdvectionScheme {
    /// Every scheme, in menu order.
    pub const ALL: [AdvectionScheme; 3] = [Self::SemiLagrangian, Self::MacCormack, Self::Rk4];

    /// The words shown in the panel.
    pub fn label(self) -> &'static str {
        match self {
            Self::SemiLagrangian => "Semi-Lagrangian",
            Self::MacCormack => "MacCormack",
            Self::Rk4 => "RK4",
        }
    }

    /// The lowercase name used in files, the CLI, JSON and the docs.
    pub fn key(self) -> &'static str {
        match self {
            Self::SemiLagrangian => "semi-lagrangian",
            Self::MacCormack => "mac-cormack",
            Self::Rk4 => "rk4",
        }
    }

    /// Parses the scheme names and their common aliases.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "semi-lagrangian" | "semilagrangian" | "semi_lagrangian" | "semi" | "first-order"
            | "first_order" | "off" | "false" => Some(Self::SemiLagrangian),
            "mac-cormack" | "maccormack" | "mac_cormack" | "second-order" | "second_order"
            | "on" | "true" => Some(Self::MacCormack),
            "rk4" | "runge-kutta" | "runge_kutta" | "rk-4" => Some(Self::Rk4),
            _ => None,
        }
    }

    /// True when this scheme turns the MacCormack correction on.
    pub fn mac_cormack(self) -> bool {
        matches!(self, Self::MacCormack)
    }

    /// True when this scheme uses the RK4 backtrace.
    pub fn rk4(self) -> bool {
        matches!(self, Self::Rk4)
    }

    /// The scheme named by the two solver flags; RK4 wins when both are set.
    pub fn from_flags(mac_cormack: bool, rk4: bool) -> Self {
        if rk4 {
            Self::Rk4
        } else if mac_cormack {
            Self::MacCormack
        } else {
            Self::SemiLagrangian
        }
    }

    /// The scheme for the solver's `mac_cormack` flag.
    pub fn from_mac_cormack(on: bool) -> Self {
        if on {
            Self::MacCormack
        } else {
            Self::SemiLagrangian
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheme_names_round_trip() {
        for scheme in AdvectionScheme::ALL {
            assert_eq!(AdvectionScheme::parse(scheme.key()), Some(scheme));
            assert_eq!(
                AdvectionScheme::from_flags(scheme.mac_cormack(), scheme.rk4()),
                scheme
            );
        }
        assert_eq!(AdvectionScheme::default(), AdvectionScheme::SemiLagrangian);
        assert_eq!(
            AdvectionScheme::parse("MacCormack"),
            Some(AdvectionScheme::MacCormack)
        );
        assert_eq!(AdvectionScheme::parse("rk4"), Some(AdvectionScheme::Rk4));
        assert_eq!(
            AdvectionScheme::from_flags(true, true),
            AdvectionScheme::Rk4
        );
        assert_eq!(AdvectionScheme::parse("nope"), None);
    }
}
