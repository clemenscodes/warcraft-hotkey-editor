use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum PrimaryAttribute {
    #[default]
    Strength,
    Agility,
    Intelligence,
}

impl Layer for PrimaryAttribute {
    type Layer = ApplicationLayer;
}

impl fmt::Display for PrimaryAttribute {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Strength => "Strength",
            Self::Agility => "Agility",
            Self::Intelligence => "Intelligence",
        };
        formatter.write_str(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_attribute_has_a_label() {
        let attributes = [
            PrimaryAttribute::Strength,
            PrimaryAttribute::Agility,
            PrimaryAttribute::Intelligence,
        ];

        let labels = attributes.map(|attribute| attribute.to_string());

        assert_eq!(labels, ["Strength", "Agility", "Intelligence"]);
    }
}
