mod attribute;
mod primary_attribute;

pub use attribute::AttributeStatistic;
pub use primary_attribute::PrimaryAttribute;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct HeroStatistics {
    strength: AttributeStatistic,
    agility: AttributeStatistic,
    intelligence: AttributeStatistic,
    primary_attribute: PrimaryAttribute,
}

impl Layer for HeroStatistics {
    type Layer = ApplicationLayer;
}

impl ReadModel for HeroStatistics {}

impl HeroStatistics {
    pub fn strength(&self) -> AttributeStatistic {
        self.strength
    }

    pub fn agility(&self) -> AttributeStatistic {
        self.agility
    }

    pub fn intelligence(&self) -> AttributeStatistic {
        self.intelligence
    }

    pub fn primary_attribute(&self) -> PrimaryAttribute {
        self.primary_attribute
    }
}

impl
    From<(
        AttributeStatistic,
        AttributeStatistic,
        AttributeStatistic,
        PrimaryAttribute,
    )> for HeroStatistics
{
    fn from(
        (strength, agility, intelligence, primary_attribute): (
            AttributeStatistic,
            AttributeStatistic,
            AttributeStatistic,
            PrimaryAttribute,
        ),
    ) -> Self {
        Self {
            strength,
            agility,
            intelligence,
            primary_attribute,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::statistics::Gain;

    #[test]
    fn a_hero_has_each_of_its_attributes() {
        let [strength, agility, intelligence] = [14, 17, 19]
            .map(|point_count| AttributeStatistic::from((point_count, Gain::from(1.5))));

        let hero = HeroStatistics::from((
            strength,
            agility,
            intelligence,
            PrimaryAttribute::Intelligence,
        ));

        assert_eq!(hero.strength(), strength);
        assert_eq!(hero.agility(), agility);
        assert_eq!(hero.intelligence(), intelligence);
        assert_eq!(hero.primary_attribute(), PrimaryAttribute::Intelligence);
    }
}
