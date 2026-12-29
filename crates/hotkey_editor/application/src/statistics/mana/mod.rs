use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Mana {
    point_count: u32,
}

impl Layer for Mana {
    type Layer = ApplicationLayer;
}

impl ReadModel for Mana {}

impl Mana {
    pub fn point_count(&self) -> u32 {
        self.point_count
    }

    pub fn is_zero(&self) -> bool {
        self.point_count == 0
    }
}

impl From<u32> for Mana {
    fn from(point_count: u32) -> Self {
        Self { point_count }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mana_has_its_count() {
        let statistic = Mana::from(300);

        assert_eq!(statistic.point_count(), 300);
        assert!(!statistic.is_zero());
        assert!(Mana::from(0).is_zero());
    }
}
