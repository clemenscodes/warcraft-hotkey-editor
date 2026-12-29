use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct Gain {
    figure: f32,
}

impl Layer for Gain {
    type Layer = ApplicationLayer;
}

impl ReadModel for Gain {}

impl Gain {
    pub fn figure(&self) -> f32 {
        self.figure
    }

    pub fn is_zero(&self) -> bool {
        self.figure == 0.0
    }
}

impl From<f32> for Gain {
    fn from(figure: f32) -> Self {
        Self { figure }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gain_has_its_figure() {
        let statistic = Gain::from(2.5);

        assert_eq!(statistic.figure(), 2.5);
        assert!(!statistic.is_zero());
        assert!(Gain::from(0.0).is_zero());
    }
}
