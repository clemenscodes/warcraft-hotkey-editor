use hotkey_editor_application as editor;
use warcraft_application as warcraft;

pub(crate) trait Translation<Counterpart> {
    fn resolve_counterpart(&self) -> Counterpart;
}

impl<Source: Translation<Counterpart>, Counterpart> Translation<Vec<Counterpart>> for [Source] {
    fn resolve_counterpart(&self) -> Vec<Counterpart> {
        self.iter().map(Source::resolve_counterpart).collect()
    }
}

impl<Source: Translation<Counterpart>, Counterpart> Translation<Option<Counterpart>>
    for Option<Source>
{
    fn resolve_counterpart(&self) -> Option<Counterpart> {
        self.as_ref().map(Source::resolve_counterpart)
    }
}

impl Translation<warcraft::identity::ObjectIdentity> for editor::identity::ObjectIdentity {
    fn resolve_counterpart(&self) -> warcraft::identity::ObjectIdentity {
        warcraft::identity::ObjectIdentity::new(self.text())
    }
}

impl Translation<editor::identity::ObjectIdentity> for warcraft::identity::ObjectIdentity {
    fn resolve_counterpart(&self) -> editor::identity::ObjectIdentity {
        editor::identity::ObjectIdentity::new(self.text())
    }
}

impl Translation<warcraft::race::Race> for editor::race::Race {
    fn resolve_counterpart(&self) -> warcraft::race::Race {
        match self {
            Self::Human => warcraft::race::Race::Human,
            Self::NightElf => warcraft::race::Race::NightElf,
            Self::Orc => warcraft::race::Race::Orc,
            Self::Undead => warcraft::race::Race::Undead,
            Self::Neutral => warcraft::race::Race::Neutral,
        }
    }
}

impl Translation<editor::race::Race> for warcraft::race::Race {
    fn resolve_counterpart(&self) -> editor::race::Race {
        match self {
            Self::Human => editor::race::Race::Human,
            Self::NightElf => editor::race::Race::NightElf,
            Self::Orc => editor::race::Race::Orc,
            Self::Undead => editor::race::Race::Undead,
            Self::Neutral => editor::race::Race::Neutral,
        }
    }
}

impl Translation<editor::unit::UnitKind> for warcraft::unit::UnitKind {
    fn resolve_counterpart(&self) -> editor::unit::UnitKind {
        match self {
            Self::Soldier => editor::unit::UnitKind::Soldier,
            Self::Worker => editor::unit::UnitKind::Worker,
            Self::Hero => editor::unit::UnitKind::Hero,
            Self::Structure => editor::unit::UnitKind::Structure,
        }
    }
}

impl Translation<warcraft::unit::UnitMode> for editor::unit::UnitMode {
    fn resolve_counterpart(&self) -> warcraft::unit::UnitMode {
        match self {
            Self::Melee => warcraft::unit::UnitMode::Melee,
            Self::Campaign => warcraft::unit::UnitMode::Campaign,
        }
    }
}

impl Translation<editor::unit::UnitMode> for warcraft::unit::UnitMode {
    fn resolve_counterpart(&self) -> editor::unit::UnitMode {
        match self {
            Self::Melee => editor::unit::UnitMode::Melee,
            Self::Campaign => editor::unit::UnitMode::Campaign,
        }
    }
}

impl Translation<warcraft::unit::filter::search::SearchField> for editor::unit::SearchField {
    fn resolve_counterpart(&self) -> warcraft::unit::filter::search::SearchField {
        match self {
            Self::UnitName => warcraft::unit::filter::search::SearchField::UnitName,
            Self::Ability => warcraft::unit::filter::search::SearchField::Ability,
        }
    }
}

impl Translation<warcraft::combat::AttackType> for editor::combat::AttackType {
    fn resolve_counterpart(&self) -> warcraft::combat::AttackType {
        match self {
            Self::NormalAttack => warcraft::combat::AttackType::NormalAttack,
            Self::PierceAttack => warcraft::combat::AttackType::PierceAttack,
            Self::SiegeAttack => warcraft::combat::AttackType::SiegeAttack,
            Self::MagicAttack => warcraft::combat::AttackType::MagicAttack,
            Self::ChaosAttack => warcraft::combat::AttackType::ChaosAttack,
            Self::HeroAttack => warcraft::combat::AttackType::HeroAttack,
            Self::SpellAttack => warcraft::combat::AttackType::SpellAttack,
            Self::UnknownType => warcraft::combat::AttackType::UnknownType,
        }
    }
}

impl Translation<editor::combat::AttackType> for warcraft::combat::AttackType {
    fn resolve_counterpart(&self) -> editor::combat::AttackType {
        match self {
            Self::NormalAttack => editor::combat::AttackType::NormalAttack,
            Self::PierceAttack => editor::combat::AttackType::PierceAttack,
            Self::SiegeAttack => editor::combat::AttackType::SiegeAttack,
            Self::MagicAttack => editor::combat::AttackType::MagicAttack,
            Self::ChaosAttack => editor::combat::AttackType::ChaosAttack,
            Self::HeroAttack => editor::combat::AttackType::HeroAttack,
            Self::SpellAttack => editor::combat::AttackType::SpellAttack,
            Self::UnknownType => editor::combat::AttackType::UnknownType,
        }
    }
}

impl Translation<warcraft::combat::DefenseType> for editor::combat::DefenseType {
    fn resolve_counterpart(&self) -> warcraft::combat::DefenseType {
        match self {
            Self::LightArmor => warcraft::combat::DefenseType::LightArmor,
            Self::MediumArmor => warcraft::combat::DefenseType::MediumArmor,
            Self::HeavyArmor => warcraft::combat::DefenseType::HeavyArmor,
            Self::Fortification => warcraft::combat::DefenseType::Fortification,
            Self::NormalArmor => warcraft::combat::DefenseType::NormalArmor,
            Self::HeroArmor => warcraft::combat::DefenseType::HeroArmor,
            Self::DivineArmor => warcraft::combat::DefenseType::DivineArmor,
            Self::Absence => warcraft::combat::DefenseType::Absence,
        }
    }
}

impl Translation<editor::combat::DefenseType> for warcraft::combat::DefenseType {
    fn resolve_counterpart(&self) -> editor::combat::DefenseType {
        match self {
            Self::LightArmor => editor::combat::DefenseType::LightArmor,
            Self::MediumArmor => editor::combat::DefenseType::MediumArmor,
            Self::HeavyArmor => editor::combat::DefenseType::HeavyArmor,
            Self::Fortification => editor::combat::DefenseType::Fortification,
            Self::NormalArmor => editor::combat::DefenseType::NormalArmor,
            Self::HeroArmor => editor::combat::DefenseType::HeroArmor,
            Self::DivineArmor => editor::combat::DefenseType::DivineArmor,
            Self::Absence => editor::combat::DefenseType::Absence,
        }
    }
}

impl Translation<editor::statistics::regeneration::RegenerationType>
    for warcraft::unit::RegenerationType
{
    fn resolve_counterpart(&self) -> editor::statistics::regeneration::RegenerationType {
        match self {
            Self::AnyTime => editor::statistics::regeneration::RegenerationType::AnyTime,
            Self::Night => editor::statistics::regeneration::RegenerationType::Night,
            Self::Blight => editor::statistics::regeneration::RegenerationType::Blight,
            Self::Absence => editor::statistics::regeneration::RegenerationType::Absence,
        }
    }
}

impl Translation<editor::statistics::hero::PrimaryAttribute> for warcraft::unit::PrimaryAttribute {
    fn resolve_counterpart(&self) -> editor::statistics::hero::PrimaryAttribute {
        match self {
            Self::Strength => editor::statistics::hero::PrimaryAttribute::Strength,
            Self::Agility => editor::statistics::hero::PrimaryAttribute::Agility,
            Self::Intelligence => editor::statistics::hero::PrimaryAttribute::Intelligence,
        }
    }
}

impl Translation<editor::matchup::MatchupStrength> for warcraft::matchup::MatchupStrength {
    fn resolve_counterpart(&self) -> editor::matchup::MatchupStrength {
        match self {
            Self::Strength => editor::matchup::MatchupStrength::Strength,
            Self::Balance => editor::matchup::MatchupStrength::Balance,
            Self::Weakness => editor::matchup::MatchupStrength::Weakness,
        }
    }
}

impl Translation<warcraft::unit::filter::mode_selection::ModeSelection>
    for editor::unit::mode::selection::ModeSelection
{
    fn resolve_counterpart(&self) -> warcraft::unit::filter::mode_selection::ModeSelection {
        match self {
            Self::NoMode => warcraft::unit::filter::mode_selection::ModeSelection::NoMode,
            Self::Mode { mode } => warcraft::unit::filter::mode_selection::ModeSelection::Mode {
                mode: mode.resolve_counterpart(),
            },
            Self::EveryMode => warcraft::unit::filter::mode_selection::ModeSelection::EveryMode,
        }
    }
}

impl Translation<warcraft::unit::filter::RaceSelection> for editor::unit::RaceSelection {
    fn resolve_counterpart(&self) -> warcraft::unit::filter::RaceSelection {
        match self {
            Self::EveryRace => warcraft::unit::filter::RaceSelection::EveryRace,
            Self::Races { races } => races.iter().map(Translation::resolve_counterpart).collect(),
        }
    }
}

impl Translation<warcraft::unit::filter::visibility::UnitVisibility>
    for editor::unit::UnitVisibility
{
    fn resolve_counterpart(&self) -> warcraft::unit::filter::visibility::UnitVisibility {
        warcraft::unit::filter::visibility::UnitVisibility::from((
            warcraft::unit::filter::visibility::PlaceholderVisibility::from(self.has_placeholders),
            warcraft::unit::filter::visibility::VariantVisibility::from(self.has_variants),
        ))
    }
}

impl Translation<warcraft::unit::filter::UnitFilter> for editor::unit::UnitFilter {
    fn resolve_counterpart(&self) -> warcraft::unit::filter::UnitFilter {
        warcraft::unit::filter::UnitFilter::from(warcraft::unit::filter::UnitFilterBlueprint {
            race: self.race.resolve_counterpart(),
            modes: self.modes.resolve_counterpart(),
            kind: None,
            visibility: self.visibility.resolve_counterpart(),
            search_text: self.search_text.clone(),
            search_field: self.search_field.resolve_counterpart(),
            search_races: self.search_races.resolve_counterpart(),
        })
    }
}

impl Translation<editor::unit::listing::UnitEntry> for warcraft::unit::listing::UnitEntry {
    fn resolve_counterpart(&self) -> editor::unit::listing::UnitEntry {
        editor::unit::listing::UnitEntry {
            identity: self.identity().resolve_counterpart(),
            kind: self.kind().resolve_counterpart(),
        }
    }
}

impl Translation<editor::unit::listing::UnitGroup> for warcraft::unit::listing::UnitGroup {
    fn resolve_counterpart(&self) -> editor::unit::listing::UnitGroup {
        editor::unit::listing::UnitGroup {
            kind: self.kind().resolve_counterpart(),
            entries: self.entries().resolve_counterpart(),
        }
    }
}

impl Translation<editor::unit::listing::UnitListing> for warcraft::unit::listing::UnitListing {
    fn resolve_counterpart(&self) -> editor::unit::listing::UnitListing {
        editor::unit::listing::UnitListing {
            entries: self.entries().resolve_counterpart(),
            groups: self.groups().resolve_counterpart(),
        }
    }
}

impl Translation<editor::matchup::Matchup> for warcraft::matchup::Matchup {
    fn resolve_counterpart(&self) -> editor::matchup::Matchup {
        editor::matchup::Matchup {
            damage_factor: self.damage_factor(),
            strength: self.strength().resolve_counterpart(),
        }
    }
}

impl Translation<editor::statistics::ArmorFigure> for warcraft::statistics::ArmorFigure {
    fn resolve_counterpart(&self) -> editor::statistics::ArmorFigure {
        editor::statistics::ArmorFigure::from(self.figure())
    }
}

impl Translation<editor::statistics::EffectiveHitPoints>
    for warcraft::statistics::EffectiveHitPoints
{
    fn resolve_counterpart(&self) -> editor::statistics::EffectiveHitPoints {
        editor::statistics::EffectiveHitPoints::from(self.figure())
    }
}

impl Translation<editor::statistics::Evasion> for warcraft::statistics::Evasion {
    fn resolve_counterpart(&self) -> editor::statistics::Evasion {
        editor::statistics::Evasion::from(self.percent())
    }
}

impl Translation<editor::statistics::Gain> for warcraft::statistics::Gain {
    fn resolve_counterpart(&self) -> editor::statistics::Gain {
        editor::statistics::Gain::from(self.figure())
    }
}

impl Translation<editor::statistics::HitPoints> for warcraft::statistics::HitPoints {
    fn resolve_counterpart(&self) -> editor::statistics::HitPoints {
        editor::statistics::HitPoints::from(self.point_count())
    }
}

impl Translation<editor::statistics::Mana> for warcraft::statistics::Mana {
    fn resolve_counterpart(&self) -> editor::statistics::Mana {
        editor::statistics::Mana::from(self.point_count())
    }
}

impl Translation<editor::statistics::attack::AttackRange>
    for warcraft::statistics::attack::AttackRange
{
    fn resolve_counterpart(&self) -> editor::statistics::attack::AttackRange {
        editor::statistics::attack::AttackRange::from(self.distance())
    }
}

impl Translation<editor::statistics::attack::AttackSpeed>
    for warcraft::statistics::attack::AttackSpeed
{
    fn resolve_counterpart(&self) -> editor::statistics::attack::AttackSpeed {
        editor::statistics::attack::AttackSpeed::from(self.cooldown())
    }
}

impl Translation<editor::statistics::damage::DamageRate>
    for warcraft::statistics::damage::DamageRate
{
    fn resolve_counterpart(&self) -> editor::statistics::damage::DamageRate {
        editor::statistics::damage::DamageRate::from(self.figure())
    }
}

impl Translation<editor::statistics::regeneration::ManaRegeneration>
    for warcraft::statistics::regeneration::ManaRegeneration
{
    fn resolve_counterpart(&self) -> editor::statistics::regeneration::ManaRegeneration {
        editor::statistics::regeneration::ManaRegeneration::from(self.figure())
    }
}

impl Translation<editor::statistics::damage::DamageRange>
    for warcraft::statistics::damage::DamageRange
{
    fn resolve_counterpart(&self) -> editor::statistics::damage::DamageRange {
        editor::statistics::damage::DamageRange::from((
            self.minimum_damage(),
            self.maximum_damage(),
        ))
    }
}

impl Translation<editor::statistics::regeneration::HitPointRegeneration>
    for warcraft::statistics::regeneration::HitPointRegeneration
{
    fn resolve_counterpart(&self) -> editor::statistics::regeneration::HitPointRegeneration {
        let regeneration_type = self.regeneration_type().resolve_counterpart();
        editor::statistics::regeneration::HitPointRegeneration::from((
            self.figure(),
            regeneration_type,
        ))
    }
}

impl Translation<editor::statistics::hero::AttributeStatistic>
    for warcraft::statistics::hero::AttributeStatistic
{
    fn resolve_counterpart(&self) -> editor::statistics::hero::AttributeStatistic {
        editor::statistics::hero::AttributeStatistic::from((
            self.point_count(),
            self.growth().resolve_counterpart(),
        ))
    }
}

impl Translation<editor::statistics::hero::HeroStatistics>
    for warcraft::statistics::hero::HeroStatistics
{
    fn resolve_counterpart(&self) -> editor::statistics::hero::HeroStatistics {
        editor::statistics::hero::HeroStatistics::from((
            self.strength().resolve_counterpart(),
            self.agility().resolve_counterpart(),
            self.intelligence().resolve_counterpart(),
            self.primary_attribute().resolve_counterpart(),
        ))
    }
}

impl Translation<editor::statistics::attack::AttackStatistics>
    for warcraft::statistics::attack::AttackStatistics
{
    fn resolve_counterpart(&self) -> editor::statistics::attack::AttackStatistics {
        editor::statistics::attack::AttackStatistics::from((
            self.damage_range().resolve_counterpart(),
            self.range().resolve_counterpart(),
            self.speed().resolve_counterpart(),
            self.attack_type().resolve_counterpart(),
            self.maybe_damage_rate().resolve_counterpart(),
        ))
    }
}

impl Translation<editor::statistics::UnitStatistics> for warcraft::statistics::UnitStatistics {
    fn resolve_counterpart(&self) -> editor::statistics::UnitStatistics {
        editor::statistics::UnitStatistics {
            hit_points: self.hit_points().resolve_counterpart(),
            hit_point_regeneration: self.hit_point_regeneration().resolve_counterpart(),
            mana: self.mana().resolve_counterpart(),
            mana_regeneration: self.mana_regeneration().resolve_counterpart(),
            armor: self.armor().resolve_counterpart(),
            defense_type: self.defense_type().resolve_counterpart(),
            effective_hit_points: self.effective_hit_points().resolve_counterpart(),
            evasion: self.evasion().resolve_counterpart(),
            attack: self.maybe_attack().resolve_counterpart(),
            hero: self.maybe_hero().resolve_counterpart(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_race_returns_from_its_translation() {
        use editor::race::Race as Counterpart;

        for value in [
            Counterpart::Human,
            Counterpart::NightElf,
            Counterpart::Orc,
            Counterpart::Undead,
            Counterpart::Neutral,
        ] {
            let translation: warcraft::race::Race = value.resolve_counterpart();

            let counterpart: Counterpart = translation.resolve_counterpart();

            assert_eq!(counterpart, value);
        }
    }

    #[test]
    fn a_mode_returns_from_its_translation() {
        use editor::unit::UnitMode as Counterpart;

        for value in [Counterpart::Melee, Counterpart::Campaign] {
            let translation: warcraft::unit::UnitMode = value.resolve_counterpart();

            let counterpart: Counterpart = translation.resolve_counterpart();

            assert_eq!(counterpart, value);
        }
    }

    #[test]
    fn an_attack_type_returns_from_its_translation() {
        use editor::combat::AttackType as Counterpart;

        for value in [
            Counterpart::NormalAttack,
            Counterpart::PierceAttack,
            Counterpart::SiegeAttack,
            Counterpart::MagicAttack,
            Counterpart::ChaosAttack,
            Counterpart::HeroAttack,
            Counterpart::SpellAttack,
            Counterpart::UnknownType,
        ] {
            let translation: warcraft::combat::AttackType = value.resolve_counterpart();

            let counterpart: Counterpart = translation.resolve_counterpart();

            assert_eq!(counterpart, value);
        }
    }

    #[test]
    fn a_defense_type_returns_from_its_translation() {
        use editor::combat::DefenseType as Counterpart;

        for value in [
            Counterpart::LightArmor,
            Counterpart::MediumArmor,
            Counterpart::HeavyArmor,
            Counterpart::Fortification,
            Counterpart::NormalArmor,
            Counterpart::HeroArmor,
            Counterpart::DivineArmor,
            Counterpart::Absence,
        ] {
            let translation: warcraft::combat::DefenseType = value.resolve_counterpart();

            let counterpart: Counterpart = translation.resolve_counterpart();

            assert_eq!(counterpart, value);
        }
    }

    #[test]
    fn a_unit_kind_has_a_counterpart() {
        use editor::unit::UnitKind as Counterpart;
        use warcraft::unit::UnitKind as Source;

        for (source, counterpart) in [
            (Source::Soldier, Counterpart::Soldier),
            (Source::Worker, Counterpart::Worker),
            (Source::Hero, Counterpart::Hero),
            (Source::Structure, Counterpart::Structure),
        ] {
            let translation: Counterpart = source.resolve_counterpart();

            assert_eq!(translation, counterpart);
        }
    }

    #[test]
    fn a_regeneration_type_has_a_counterpart() {
        use editor::statistics::regeneration::RegenerationType as Counterpart;
        use warcraft::unit::RegenerationType as Source;

        for (source, counterpart) in [
            (Source::AnyTime, Counterpart::AnyTime),
            (Source::Night, Counterpart::Night),
            (Source::Blight, Counterpart::Blight),
            (Source::Absence, Counterpart::Absence),
        ] {
            let translation: Counterpart = source.resolve_counterpart();

            assert_eq!(translation, counterpart);
        }
    }

    #[test]
    fn a_primary_attribute_has_a_counterpart() {
        use editor::statistics::hero::PrimaryAttribute as Counterpart;
        use warcraft::unit::PrimaryAttribute as Source;

        for (source, counterpart) in [
            (Source::Strength, Counterpart::Strength),
            (Source::Agility, Counterpart::Agility),
            (Source::Intelligence, Counterpart::Intelligence),
        ] {
            let translation: Counterpart = source.resolve_counterpart();

            assert_eq!(translation, counterpart);
        }
    }

    #[test]
    fn a_matchup_strength_has_a_counterpart() {
        use editor::matchup::MatchupStrength as Counterpart;
        use warcraft::matchup::MatchupStrength as Source;

        for (source, counterpart) in [
            (Source::Strength, Counterpart::Strength),
            (Source::Balance, Counterpart::Balance),
            (Source::Weakness, Counterpart::Weakness),
        ] {
            let translation: Counterpart = source.resolve_counterpart();

            assert_eq!(translation, counterpart);
        }
    }

    #[test]
    fn a_selection_of_modes_and_races_has_a_counterpart() {
        use editor::unit::RaceSelection;
        use editor::unit::mode::selection::ModeSelection;
        use warcraft::unit::filter::mode_selection;

        let mode = editor::unit::UnitMode::Campaign;
        let selections = [
            ModeSelection::NoMode,
            ModeSelection::Mode { mode },
            ModeSelection::EveryMode,
        ];
        let modes = selections.map(|selection| selection.resolve_counterpart());
        let races = [editor::race::Race::Orc].into_iter().collect();
        let race_selection = RaceSelection::Races { races };

        let translation: warcraft::unit::filter::RaceSelection = race_selection
            .resolve_counterpart();

        let races = [warcraft::race::Race::Orc].into_iter().collect();
        assert_eq!(translation, races);
        assert_eq!(
            modes,
            [
                mode_selection::ModeSelection::NoMode,
                mode_selection::ModeSelection::Mode {
                    mode: warcraft::unit::UnitMode::Campaign,
                },
                mode_selection::ModeSelection::EveryMode,
            ]
        );
    }
}
