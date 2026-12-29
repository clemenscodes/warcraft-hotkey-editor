pub mod cross_unit;
pub mod unit;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct CollisionSummary {
    pub group_count: usize,
    pub position_count: usize,
    pub hotkey_count: usize,
}

impl Layer for CollisionSummary {
    type Layer = ApplicationLayer;
}

impl ReadModel for CollisionSummary {}

impl CollisionSummary {
    pub fn count_collisions(&self) -> usize {
        self.group_count + self.position_count + self.hotkey_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_summary_counts_the_collisions_of_every_kind() {
        let summary = CollisionSummary {
            group_count: 1,
            position_count: 2,
            hotkey_count: 4,
        };

        assert_eq!(summary.count_collisions(), 7);
    }
}
