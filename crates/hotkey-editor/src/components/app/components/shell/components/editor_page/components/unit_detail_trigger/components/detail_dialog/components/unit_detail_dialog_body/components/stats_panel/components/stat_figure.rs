use warcraft_core_combat::AttackType;
use warcraft_core_combat::DefenseType;
use warcraft_core_statistics::ArmorFigure;
use warcraft_core_statistics::AttackRange;
use warcraft_core_statistics::AttackSpeed;
use warcraft_core_statistics::AttributeStatistic;
use warcraft_core_statistics::DamageRange;
use warcraft_core_statistics::DamageRate;
use warcraft_core_statistics::EffectiveHitPoints;
use warcraft_core_statistics::Evasion;
use warcraft_core_statistics::Gain;
use warcraft_core_statistics::HitPointRegeneration;
use warcraft_core_statistics::HitPoints;
use warcraft_core_statistics::Mana;
use warcraft_core_statistics::ManaRegeneration;

pub trait StatFigure: Copy + PartialEq + 'static {
    fn display(&self) -> String;

    fn is_neutral(&self) -> bool;
}

impl StatFigure for HitPoints {
    fn display(&self) -> String {
        let value = self.point_count();
        value.to_string()
    }

    fn is_neutral(&self) -> bool {
        false
    }
}

impl StatFigure for Mana {
    fn display(&self) -> String {
        let value = self.point_count();
        value.to_string()
    }

    fn is_neutral(&self) -> bool {
        let mana = *self;
        mana.is_zero()
    }
}

impl StatFigure for ArmorFigure {
    fn display(&self) -> String {
        let value = self.figure();
        format!("{value:.0}")
    }

    fn is_neutral(&self) -> bool {
        false
    }
}

impl StatFigure for EffectiveHitPoints {
    fn display(&self) -> String {
        let value = self.figure();
        format!("{value:.0}")
    }

    fn is_neutral(&self) -> bool {
        false
    }
}

impl StatFigure for Evasion {
    fn display(&self) -> String {
        let percent = self.percent();
        format!("{percent:.0}%")
    }

    fn is_neutral(&self) -> bool {
        false
    }
}

impl StatFigure for Gain {
    fn display(&self) -> String {
        let value = self.figure();
        format!("+{value:.1}")
    }

    fn is_neutral(&self) -> bool {
        let gain = *self;
        gain.is_zero()
    }
}

impl StatFigure for HitPointRegeneration {
    fn display(&self) -> String {
        let value = self.figure();
        format!("+{value:.2}")
    }

    fn is_neutral(&self) -> bool {
        let regen = *self;
        regen.is_zero()
    }
}

impl StatFigure for ManaRegeneration {
    fn display(&self) -> String {
        let value = self.figure();
        format!("+{value:.2}")
    }

    fn is_neutral(&self) -> bool {
        let regen = *self;
        regen.is_zero()
    }
}

impl StatFigure for AttributeStatistic {
    fn display(&self) -> String {
        let value = self.point_count();
        value.to_string()
    }

    fn is_neutral(&self) -> bool {
        false
    }
}

impl StatFigure for DamageRange {
    fn display(&self) -> String {
        let minimum = self.minimum_damage();
        let maximum = self.maximum_damage();
        format!("{minimum}\u{2013}{maximum}")
    }

    fn is_neutral(&self) -> bool {
        false
    }
}

impl StatFigure for AttackRange {
    fn display(&self) -> String {
        let value = self.distance();
        value.to_string()
    }

    fn is_neutral(&self) -> bool {
        false
    }
}

impl StatFigure for AttackSpeed {
    fn display(&self) -> String {
        let cooldown_seconds = self.cooldown();
        format!("{cooldown_seconds:.2}s")
    }

    fn is_neutral(&self) -> bool {
        false
    }
}

impl StatFigure for DamageRate {
    fn display(&self) -> String {
        let value = self.figure();
        format!("{value:.1}")
    }

    fn is_neutral(&self) -> bool {
        false
    }
}

impl StatFigure for DefenseType {
    fn display(&self) -> String {
        self.to_string()
    }

    fn is_neutral(&self) -> bool {
        false
    }
}

impl StatFigure for AttackType {
    fn display(&self) -> String {
        self.to_string()
    }

    fn is_neutral(&self) -> bool {
        false
    }
}
