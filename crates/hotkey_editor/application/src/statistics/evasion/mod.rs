use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct Evasion {
    percent: f32,
}

impl Layer for Evasion {
    type Layer = ApplicationLayer;
}

impl ReadModel for Evasion {}

impl Evasion {
    pub fn percent(&self) -> f32 {
        self.percent
    }

    pub fn is_zero(&self) -> bool {
        self.percent == 0.0
    }
}

impl From<f32> for Evasion {
    fn from(percent: f32) -> Self {
        Self { percent }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_evasion_has_its_percent() {
        let statistic = Evasion::from(2.5);

        assert_eq!(statistic.percent(), 2.5);
        assert!(!statistic.is_zero());
        assert!(Evasion::from(0.0).is_zero());
    }
}
