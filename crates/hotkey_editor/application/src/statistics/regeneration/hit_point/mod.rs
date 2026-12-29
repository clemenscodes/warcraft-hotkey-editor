use crate::statistics::regeneration::RegenerationType;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct HitPointRegeneration {
    figure: f32,
    regeneration_type: RegenerationType,
}

impl Layer for HitPointRegeneration {
    type Layer = ApplicationLayer;
}

impl ReadModel for HitPointRegeneration {}

impl HitPointRegeneration {
    pub fn figure(&self) -> f32 {
        self.figure
    }

    pub fn regeneration_type(&self) -> RegenerationType {
        self.regeneration_type
    }

    pub fn is_zero(&self) -> bool {
        self.figure == 0.0
    }
}

impl From<(f32, RegenerationType)> for HitPointRegeneration {
    fn from((figure, regeneration_type): (f32, RegenerationType)) -> Self {
        Self {
            figure,
            regeneration_type,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_regeneration_has_its_figure_and_its_type() {
        let regeneration = HitPointRegeneration::from((0.5, RegenerationType::Night));

        assert_eq!(regeneration.figure(), 0.5);
        assert_eq!(regeneration.regeneration_type(), RegenerationType::Night);
        assert!(!regeneration.is_zero());
        assert!(HitPointRegeneration::default().is_zero());
    }
}
