mod range;
mod speed;

pub use range::AttackRange;
pub use speed::AttackSpeed;

use crate::combat::AttackType;
use crate::statistics::damage::{DamageRange, DamageRate};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct AttackStatistics {
    damage_range: DamageRange,
    range: AttackRange,
    speed: AttackSpeed,
    attack_type: AttackType,
    damage_rate: Option<DamageRate>,
}

impl Layer for AttackStatistics {
    type Layer = ApplicationLayer;
}

impl ReadModel for AttackStatistics {}

impl AttackStatistics {
    pub fn damage_range(&self) -> DamageRange {
        self.damage_range
    }

    pub fn range(&self) -> AttackRange {
        self.range
    }

    pub fn speed(&self) -> AttackSpeed {
        self.speed
    }

    pub fn attack_type(&self) -> AttackType {
        self.attack_type
    }

    pub fn maybe_damage_rate(&self) -> Option<DamageRate> {
        self.damage_rate
    }
}

impl
    From<(
        DamageRange,
        AttackRange,
        AttackSpeed,
        AttackType,
        Option<DamageRate>,
    )> for AttackStatistics
{
    fn from(
        (damage_range, range, speed, attack_type, damage_rate): (
            DamageRange,
            AttackRange,
            AttackSpeed,
            AttackType,
            Option<DamageRate>,
        ),
    ) -> Self {
        Self {
            damage_range,
            range,
            speed,
            attack_type,
            damage_rate,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_attack_has_the_figures_it_is_made_of() {
        let damage_range = DamageRange::from((12, 13));
        let range = AttackRange::from(90);
        let speed = AttackSpeed::from(1.35);
        let attack_type = AttackType::NormalAttack;
        let damage_rate = Some(DamageRate::from(9.25));

        let attack = AttackStatistics::from((damage_range, range, speed, attack_type, damage_rate));

        assert_eq!(attack.damage_range(), damage_range);
        assert_eq!(attack.range(), range);
        assert_eq!(attack.speed(), speed);
        assert_eq!(attack.attack_type(), attack_type);
        assert_eq!(attack.maybe_damage_rate(), damage_rate);
    }
}
