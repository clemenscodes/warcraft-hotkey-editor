mod error;

use crate::unit::UnitMode;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use error::ModeSelectionError;
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum ModeSelection {
    NoMode,
    Mode { mode: UnitMode },
    EveryMode,
}

impl Layer for ModeSelection {
    type Layer = ApplicationLayer;
}

impl Default for ModeSelection {
    fn default() -> Self {
        let mode = UnitMode::default();
        Self::Mode { mode }
    }
}

impl From<UnitMode> for ModeSelection {
    fn from(mode: UnitMode) -> Self {
        Self::Mode { mode }
    }
}

impl FromIterator<UnitMode> for ModeSelection {
    fn from_iter<Modes: IntoIterator<Item = UnitMode>>(modes: Modes) -> Self {
        let modes = modes.into_iter();
        modes.fold(Self::NoMode, |selection, mode| match selection {
            Self::NoMode => Self::Mode { mode },
            Self::Mode {
                mode: selected_mode,
            } if selected_mode == mode => selection,
            Self::Mode { .. } | Self::EveryMode => Self::EveryMode,
        })
    }
}

impl ModeSelection {
    pub fn has_mode(&self, mode: UnitMode) -> bool {
        match self {
            Self::NoMode => false,
            Self::Mode {
                mode: selected_mode,
            } => *selected_mode == mode,
            Self::EveryMode => true,
        }
    }

    pub fn toggle_mode(&self, mode: UnitMode) -> Self {
        match self {
            Self::NoMode => Self::Mode { mode },
            Self::Mode {
                mode: selected_mode,
            } => Self::from_iter([*selected_mode, mode]),
            Self::EveryMode => match mode {
                UnitMode::Melee => Self::from(UnitMode::Campaign),
                UnitMode::Campaign => Self::from(UnitMode::Melee),
            },
        }
    }
}

impl fmt::Display for ModeSelection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoMode => Ok(()),
            Self::Mode { mode } => write!(formatter, "{mode}"),
            Self::EveryMode => {
                write!(formatter, "{},{}", UnitMode::Melee, UnitMode::Campaign)
            }
        }
    }
}

impl FromStr for ModeSelection {
    type Err = ModeSelectionError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mode_names = text.split(',').map(str::trim);
        let modes = mode_names.flat_map(UnitMode::try_from);
        match Self::from_iter(modes) {
            Self::NoMode => Err(ModeSelectionError::from(text)),
            Self::Mode { mode } => Ok(Self::Mode { mode }),
            Self::EveryMode => Ok(Self::EveryMode),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MELEE: ModeSelection = ModeSelection::Mode {
        mode: UnitMode::Melee,
    };
    const CAMPAIGN: ModeSelection = ModeSelection::Mode {
        mode: UnitMode::Campaign,
    };

    #[test]
    fn a_toggle_adds_a_mode_and_leaves_the_other_one() {
        let selection = MELEE;

        let mode_selection = selection.toggle_mode(UnitMode::Campaign);

        assert_eq!(mode_selection, ModeSelection::EveryMode);
        assert_eq!(
            CAMPAIGN.toggle_mode(UnitMode::Melee),
            ModeSelection::EveryMode
        );
        assert_eq!(ModeSelection::NoMode.toggle_mode(UnitMode::Melee), MELEE);
    }

    #[test]
    fn a_toggle_removes_a_mode_and_leaves_the_other_one() {
        let selection = ModeSelection::EveryMode;

        let selections = [UnitMode::Melee, UnitMode::Campaign]
            .map(|mode| selection.toggle_mode(mode));

        assert_eq!(selections, [CAMPAIGN, MELEE]);
    }

    #[test]
    fn a_toggle_never_removes_the_last_mode() {
        let selection = MELEE;

        let mode_selection = selection.toggle_mode(UnitMode::Melee);

        assert_eq!(mode_selection, selection);
    }

    #[test]
    fn a_selection_has_exactly_its_modes() {
        let selections = [
            ModeSelection::NoMode,
            MELEE,
            CAMPAIGN,
            ModeSelection::EveryMode,
        ];

        let selected_modes = selections.map(|selection| {
            [UnitMode::Melee, UnitMode::Campaign].map(|mode| selection.has_mode(mode))
        });

        let expectation = [[false, false], [true, false], [false, true], [true, true]];
        assert_eq!(selected_modes, expectation);
    }

    #[test]
    fn a_selection_is_parsed_from_the_text_it_reads_as() {
        let selections = [MELEE, CAMPAIGN, ModeSelection::EveryMode];

        let texts = selections.map(|selection| selection.to_string());

        assert_eq!(texts, ["melee", "campaign", "melee,campaign"]);
        assert_eq!(texts.map(|text| text.parse()), selections.map(Ok));
    }

    #[test]
    fn a_selection_without_a_mode_reads_as_an_empty_text_that_is_an_error() {
        let text = ModeSelection::NoMode.to_string();

        let selection = ModeSelection::from_str(&text);

        assert_eq!(text, "");
        assert_eq!(selection, Err(ModeSelectionError::from("")));
    }

    #[test]
    fn a_name_of_no_mode_is_ignored_beside_the_name_of_one() {
        let text = " melee ,nonsense";

        let selection = ModeSelection::from_str(text);

        assert_eq!(selection, Ok(MELEE));
    }

    #[test]
    fn the_default_selection_is_melee_alone() {
        let selection = ModeSelection::default();

        let expectation = ModeSelection::from(UnitMode::Melee);
        assert_eq!(selection, expectation);
        assert_eq!(selection, MELEE);
    }
}
