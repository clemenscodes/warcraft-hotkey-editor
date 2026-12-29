use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct DamageRange {
    minimum_damage: u32,
    maximum_damage: u32,
}

impl Layer for DamageRange {
    type Layer = ApplicationLayer;
}

impl ReadModel for DamageRange {}

impl DamageRange {
    pub fn minimum_damage(&self) -> u32 {
        self.minimum_damage
    }

    pub fn maximum_damage(&self) -> u32 {
        self.maximum_damage
    }
}

impl From<(u32, u32)> for DamageRange {
    fn from((minimum_damage, maximum_damage): (u32, u32)) -> Self {
        Self {
            minimum_damage,
            maximum_damage,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_has_both_its_ends() {
        let damage_range = DamageRange::from((12, 13));

        assert_eq!(damage_range.minimum_damage(), 12);
        assert_eq!(damage_range.maximum_damage(), 13);
    }
}
