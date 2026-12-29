use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct EffectiveHitPoints {
    figure: f32,
}

impl Layer for EffectiveHitPoints {
    type Layer = ApplicationLayer;
}

impl ReadModel for EffectiveHitPoints {}

impl EffectiveHitPoints {
    pub fn figure(&self) -> f32 {
        self.figure
    }
}

impl From<f32> for EffectiveHitPoints {
    fn from(figure: f32) -> Self {
        Self { figure }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effective_hit_points_have_their_figure() {
        let statistic = EffectiveHitPoints::from(2.5);

        assert_eq!(statistic.figure(), 2.5);
    }
}
