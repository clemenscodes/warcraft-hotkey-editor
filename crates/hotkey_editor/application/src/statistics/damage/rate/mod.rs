use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct DamageRate {
    figure: f32,
}

impl Layer for DamageRate {
    type Layer = ApplicationLayer;
}

impl ReadModel for DamageRate {}

impl DamageRate {
    pub fn figure(&self) -> f32 {
        self.figure
    }
}

impl From<f32> for DamageRate {
    fn from(figure: f32) -> Self {
        Self { figure }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rate_has_its_figure() {
        let statistic = DamageRate::from(2.5);

        assert_eq!(statistic.figure(), 2.5);
    }
}
