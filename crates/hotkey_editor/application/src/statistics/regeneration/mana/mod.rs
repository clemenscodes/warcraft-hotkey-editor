use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct ManaRegeneration {
    figure: f32,
}

impl Layer for ManaRegeneration {
    type Layer = ApplicationLayer;
}

impl ReadModel for ManaRegeneration {}

impl ManaRegeneration {
    pub fn figure(&self) -> f32 {
        self.figure
    }

    pub fn is_zero(&self) -> bool {
        self.figure == 0.0
    }
}

impl From<f32> for ManaRegeneration {
    fn from(figure: f32) -> Self {
        Self { figure }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_regeneration_has_its_figure() {
        let statistic = ManaRegeneration::from(2.5);

        assert_eq!(statistic.figure(), 2.5);
        assert!(!statistic.is_zero());
        assert!(ManaRegeneration::from(0.0).is_zero());
    }
}
