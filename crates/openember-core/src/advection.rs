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
}

impl AdvectionScheme {
    /// Every scheme, in menu order.
    pub const ALL: [AdvectionScheme; 2] = [Self::SemiLagrangian, Self::MacCormack];

    /// The words shown in the panel.
    pub fn label(self) -> &'static str {
        match self {
            Self::SemiLagrangian => "Semi-Lagrangian",
            Self::MacCormack => "MacCormack",
        }
    }

    /// The lowercase name used in files, the CLI, JSON and the docs.
    pub fn key(self) -> &'static str {
        match self {
            Self::SemiLagrangian => "semi-lagrangian",
            Self::MacCormack => "mac-cormack",
        }
    }

    /// Parses the scheme names and their common aliases.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "semi-lagrangian" | "semilagrangian" | "semi_lagrangian" | "semi" | "first-order"
            | "first_order" | "off" | "false" => Some(Self::SemiLagrangian),
            "mac-cormack" | "maccormack" | "mac_cormack" | "second-order" | "second_order"
            | "on" | "true" => Some(Self::MacCormack),
            _ => None,
        }
    }

    /// True when this scheme turns the MacCormack correction on.
    pub fn mac_cormack(self) -> bool {
        matches!(self, Self::MacCormack)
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
                AdvectionScheme::from_mac_cormack(scheme.mac_cormack()),
                scheme
            );
        }
        assert_eq!(AdvectionScheme::default(), AdvectionScheme::SemiLagrangian);
        assert_eq!(
            AdvectionScheme::parse("MacCormack"),
            Some(AdvectionScheme::MacCormack)
        );
        assert_eq!(AdvectionScheme::parse("nope"), None);
    }
}
