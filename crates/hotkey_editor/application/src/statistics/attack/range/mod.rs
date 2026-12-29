use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct AttackRange {
    distance: u32,
}

impl Layer for AttackRange {
    type Layer = ApplicationLayer;
}

impl ReadModel for AttackRange {}

impl AttackRange {
    pub fn distance(&self) -> u32 {
        self.distance
    }

    pub fn is_zero(&self) -> bool {
        self.distance == 0
    }
}

impl From<u32> for AttackRange {
    fn from(distance: u32) -> Self {
        Self { distance }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_has_its_distance() {
        let statistic = AttackRange::from(600);

        assert_eq!(statistic.distance(), 600);
        assert!(!statistic.is_zero());
        assert!(AttackRange::from(0).is_zero());
    }
}
