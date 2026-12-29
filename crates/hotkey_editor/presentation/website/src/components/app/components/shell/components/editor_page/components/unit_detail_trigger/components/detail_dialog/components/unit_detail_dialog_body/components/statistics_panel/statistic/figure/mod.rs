use hotkey_editor_application::combat::AttackType;
use hotkey_editor_application::combat::DefenseType;
use hotkey_editor_application::statistics::ArmorFigure;
use hotkey_editor_application::statistics::EffectiveHitPoints;
use hotkey_editor_application::statistics::Evasion;
use hotkey_editor_application::statistics::Gain;
use hotkey_editor_application::statistics::HitPoints;
use hotkey_editor_application::statistics::Mana;
use hotkey_editor_application::statistics::attack::AttackRange;
use hotkey_editor_application::statistics::attack::AttackSpeed;
use hotkey_editor_application::statistics::damage::DamageRange;
use hotkey_editor_application::statistics::damage::DamageRate;
use hotkey_editor_application::statistics::hero::AttributeStatistic;
use hotkey_editor_application::statistics::regeneration::HitPointRegeneration;
use hotkey_editor_application::statistics::regeneration::ManaRegeneration;

pub trait StatisticFigure: Copy + PartialEq + 'static {
    fn compose_figure_text(&self) -> String;
}

pub trait NeutralFigure: StatisticFigure {
    fn neutral_state(&self) -> bool;
}

impl StatisticFigure for HitPoints {
    fn compose_figure_text(&self) -> String {
        let value = self.point_count();
        value.to_string()
    }
}

impl StatisticFigure for Mana {
    fn compose_figure_text(&self) -> String {
        let value = self.point_count();
        value.to_string()
    }
}

impl NeutralFigure for Mana {
    fn neutral_state(&self) -> bool {
        let mana = *self;
        mana.is_zero()
    }
}

impl StatisticFigure for ArmorFigure {
    fn compose_figure_text(&self) -> String {
        let value = self.figure();
        format!("{value:.0}")
    }
}

impl StatisticFigure for EffectiveHitPoints {
    fn compose_figure_text(&self) -> String {
        let value = self.figure();
        format!("{value:.0}")
    }
}

impl StatisticFigure for Evasion {
    fn compose_figure_text(&self) -> String {
        let percent = self.percent();
        format!("{percent:.0}%")
    }
}

impl StatisticFigure for Gain {
    fn compose_figure_text(&self) -> String {
        let value = self.figure();
        format!("+{value:.1}")
    }
}

impl NeutralFigure for Gain {
    fn neutral_state(&self) -> bool {
        let gain = *self;
        gain.is_zero()
    }
}

impl StatisticFigure for HitPointRegeneration {
    fn compose_figure_text(&self) -> String {
        let value = self.figure();
        format!("+{value:.2}")
    }
}

impl NeutralFigure for HitPointRegeneration {
    fn neutral_state(&self) -> bool {
        let regeneration = *self;
        regeneration.is_zero()
    }
}

impl StatisticFigure for ManaRegeneration {
    fn compose_figure_text(&self) -> String {
        let value = self.figure();
        format!("+{value:.2}")
    }
}

impl NeutralFigure for ManaRegeneration {
    fn neutral_state(&self) -> bool {
        let regeneration = *self;
        regeneration.is_zero()
    }
}

impl StatisticFigure for AttributeStatistic {
    fn compose_figure_text(&self) -> String {
        let value = self.point_count();
        value.to_string()
    }
}

impl StatisticFigure for DamageRange {
    fn compose_figure_text(&self) -> String {
        let minimum = self.minimum_damage();
        let maximum = self.maximum_damage();
        format!("{minimum}\u{2013}{maximum}")
    }
}

impl StatisticFigure for AttackRange {
    fn compose_figure_text(&self) -> String {
        let value = self.distance();
        value.to_string()
    }
}

impl StatisticFigure for AttackSpeed {
    fn compose_figure_text(&self) -> String {
        let cooldown_seconds = self.cooldown();
        format!("{cooldown_seconds:.2}s")
    }
}

impl StatisticFigure for DamageRate {
    fn compose_figure_text(&self) -> String {
        let value = self.figure();
        format!("{value:.1}")
    }
}

impl StatisticFigure for DefenseType {
    fn compose_figure_text(&self) -> String {
        self.to_string()
    }
}

impl StatisticFigure for AttackType {
    fn compose_figure_text(&self) -> String {
        self.to_string()
    }
}
