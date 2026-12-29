use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct AttackSpeed {
    cooldown: f32,
}

impl Layer for AttackSpeed {
    type Layer = ApplicationLayer;
}

impl ReadModel for AttackSpeed {}

impl AttackSpeed {
    pub fn cooldown(&self) -> f32 {
        self.cooldown
    }
}

impl From<f32> for AttackSpeed {
    fn from(cooldown: f32) -> Self {
        Self { cooldown }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_speed_has_its_cooldown() {
        let statistic = AttackSpeed::from(2.5);

        assert_eq!(statistic.cooldown(), 2.5);
    }
}
