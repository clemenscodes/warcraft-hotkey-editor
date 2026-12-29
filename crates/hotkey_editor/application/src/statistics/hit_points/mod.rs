use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct HitPoints {
    point_count: u32,
}

impl Layer for HitPoints {
    type Layer = ApplicationLayer;
}

impl ReadModel for HitPoints {}

impl HitPoints {
    pub fn point_count(&self) -> u32 {
        self.point_count
    }
}

impl From<u32> for HitPoints {
    fn from(point_count: u32) -> Self {
        Self { point_count }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_points_have_their_count() {
        let statistic = HitPoints::from(420);

        assert_eq!(statistic.point_count(), 420);
    }
}
