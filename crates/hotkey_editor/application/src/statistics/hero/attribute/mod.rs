use crate::statistics::Gain;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct AttributeStatistic {
    point_count: u32,
    growth: Gain,
}

impl Layer for AttributeStatistic {
    type Layer = ApplicationLayer;
}

impl ReadModel for AttributeStatistic {}

impl AttributeStatistic {
    pub fn point_count(&self) -> u32 {
        self.point_count
    }

    pub fn growth(&self) -> Gain {
        self.growth
    }
}

impl From<(u32, Gain)> for AttributeStatistic {
    fn from((point_count, growth): (u32, Gain)) -> Self {
        Self {
            point_count,
            growth,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_attribute_has_its_points_and_its_growth() {
        let attribute = AttributeStatistic::from((14, Gain::from(1.8)));

        assert_eq!(attribute.point_count(), 14);
        assert_eq!(attribute.growth(), Gain::from(1.8));
    }
}
