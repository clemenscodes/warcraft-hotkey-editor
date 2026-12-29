mod error;
pub mod selection;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use error::UnitModeError;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum UnitMode {
    #[default]
    Melee,
    Campaign,
}

impl Layer for UnitMode {
    type Layer = ApplicationLayer;
}

impl TryFrom<&str> for UnitMode {
    type Error = UnitModeError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        match text {
            "melee" => Ok(Self::Melee),
            "campaign" => Ok(Self::Campaign),
            _ => Err(UnitModeError::from(text)),
        }
    }
}

impl fmt::Display for UnitMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Melee => "melee",
            Self::Campaign => "campaign",
        };
        formatter.write_str(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mode_is_made_of_the_text_it_reads_as() {
        let texts = ["melee", "campaign"];

        let modes = texts.map(UnitMode::try_from);

        assert_eq!(modes, [Ok(UnitMode::Melee), Ok(UnitMode::Campaign)]);
        assert_eq!(UnitMode::Melee.to_string(), "melee");
        assert_eq!(UnitMode::Campaign.to_string(), "campaign");
    }

    #[test]
    fn a_text_that_names_no_mode_is_an_error() {
        let text = "Melee";

        let mode = UnitMode::try_from(text);

        assert_eq!(mode, Err(UnitModeError::from("Melee")));
    }
}
