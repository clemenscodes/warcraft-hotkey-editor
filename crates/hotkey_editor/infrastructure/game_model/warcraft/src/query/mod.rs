use crate::model::GameModel;
use crate::translation::Translation;
use domain_driven_design_application::query::{Query, SynchronousQueryHandler};
use hotkey_editor_application::game::query::unit::UnitProfileQuery;
use hotkey_editor_application::game::query::unit::UnitRosterQuery;
use hotkey_editor_application::game::query::unit::UnitStatisticsQuery;
use hotkey_editor_application::game::query::{
    DefaultUnitQuery, IdentityQuery, MatchupQuery, ObjectQuery, VersionQuery,
};
use hotkey_editor_application::game::{GameObject, UnitProfile, model};
use hotkey_editor_application::slot::IconPath;
use hotkey_editor_application::unit::UnitFilter;
use warcraft_application::version::Version;
use warcraft_application::{matchup, unit};

fn resolve_icon(path: &str) -> IconPath {
    let path = String::from(path);
    IconPath::CatalogIcon { path }
}

impl model::GameModel<UnitFilter> for GameModel {
    fn answer_query(&self, query: &UnitFilter) -> <UnitFilter as Query>::Output {
        self.units
            .resolve_query(query.resolve_counterpart())
            .resolve_counterpart()
    }
}

impl model::GameModel<DefaultUnitQuery> for GameModel {
    fn answer_query(&self, query: &DefaultUnitQuery) -> <DefaultUnitQuery as Query>::Output {
        let race = query.race.resolve_counterpart();
        let modes = query.modes.resolve_counterpart();
        let default_query = unit::default_unit::DefaultUnitQuery::from((race, modes));
        let default_unit = self.units.resolve_query(default_query);
        default_unit
            .maybe_entry()
            .map(|entry| entry.identity().resolve_counterpart())
    }
}

impl model::GameModel<UnitRosterQuery> for GameModel {
    fn answer_query(&self, query: &UnitRosterQuery) -> <UnitRosterQuery as Query>::Output {
        let visibility = query.visibility.resolve_counterpart();
        let roster_query = unit::roster::UnitRosterQuery::from(visibility);
        self.units
            .resolve_query(roster_query)
            .entries()
            .resolve_counterpart()
    }
}

impl model::GameModel<UnitStatisticsQuery> for GameModel {
    fn answer_query(&self, query: &UnitStatisticsQuery) -> <UnitStatisticsQuery as Query>::Output {
        let unit_identity = query.unit_identity.resolve_counterpart();
        let statistics_query = unit::statistics::UnitStatisticsQuery::from((
            unit_identity,
            query.hero_level,
        ));
        match self.units.resolve_query(statistics_query) {
            Ok(statistics) => Some(statistics.resolve_counterpart()),
            Err(unit::statistics::UnitStatisticsError { .. }) => None,
        }
    }
}

impl model::GameModel<MatchupQuery> for GameModel {
    fn answer_query(&self, query: &MatchupQuery) -> <MatchupQuery as Query>::Output {
        let matchup_query = matchup::MatchupQuery::from((
            query.attack_type.resolve_counterpart(),
            query.defense_type.resolve_counterpart(),
        ));
        self.matchups
            .resolve_query(matchup_query)
            .resolve_counterpart()
    }
}

impl model::GameModel<IdentityQuery> for GameModel {
    fn answer_query(&self, query: &IdentityQuery) -> <IdentityQuery as Query>::Output {
        let object_identity = self.catalog.maybe_identity(&query.text);
        object_identity.resolve_counterpart()
    }
}

impl model::GameModel<ObjectQuery> for GameModel {
    fn answer_query(&self, query: &ObjectQuery) -> <ObjectQuery as Query>::Output {
        let object_identity = query.object_identity.resolve_counterpart();
        let object = self.catalog.maybe_object(object_identity)?;
        let unit = self.catalog.maybe_unit(object_identity);
        Some(GameObject {
            name: object.names().first().cloned(),
            icon: object.icons().first().map(|path| resolve_icon(path)),
            race: object.maybe_race().resolve_counterpart(),
            mode: unit.map(|unit| unit.mode().resolve_counterpart()),
        })
    }
}

impl model::GameModel<UnitProfileQuery> for GameModel {
    fn answer_query(&self, query: &UnitProfileQuery) -> <UnitProfileQuery as Query>::Output {
        let unit_view = self
            .units
            .maybe_unit(query.unit_identity.resolve_counterpart())?;
        let unit = self.catalog.maybe_unit(unit_view.identity());
        let hero_attributes = unit.and_then(|unit| unit.maybe_hero_attributes());
        Some(UnitProfile {
            name: String::from(unit_view.display_name()),
            icon: unit_view.maybe_icon().map(resolve_icon),
            description: String::from(unit_view.maybe_ubertip().unwrap_or_default()),
            has_hero_attributes: hero_attributes.is_some(),
        })
    }
}

impl model::GameModel<VersionQuery> for GameModel {
    fn answer_query(&self, _: &VersionQuery) -> <VersionQuery as Query>::Output {
        Version::SUPPORTED_VERSION.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::tests::fixture::model_factory;
    use hotkey_editor_application::combat::{AttackType, DefenseType};
    use hotkey_editor_application::identity::ObjectIdentity;
    use hotkey_editor_application::matchup::MatchupStrength;
    use hotkey_editor_application::race::Race;
    use hotkey_editor_application::unit::mode::selection::ModeSelection;
    use hotkey_editor_application::unit::{RaceSelection, SearchField, UnitMode, UnitVisibility};
    use model::GameModel as _;

    #[test]
    fn a_search_lists_the_units_of_its_race_and_name() {
        let game_model = model_factory();
        let unit_filter = UnitFilter {
            race: Race::Human,
            modes: ModeSelection::Mode {
                mode: UnitMode::Melee,
            },
            visibility: UnitVisibility::default(),
            search_text: String::from("Footman"),
            search_field: SearchField::UnitName,
            search_races: RaceSelection::EveryRace,
        };
        let race_filter = UnitFilter {
            search_text: String::from("  "),
            search_races: RaceSelection::EveryRace,
            ..unit_filter.clone()
        };
        let ability_filter = UnitFilter {
            search_text: String::from("Defend"),
            search_field: SearchField::Ability,
            ..unit_filter.clone()
        };

        let soldiers = game_model.answer_query(&unit_filter);
        let listing = game_model.answer_query(&race_filter);
        let carriers = game_model.answer_query(&ability_filter);

        let soldier = ObjectIdentity::from("hfoo");
        for entries in [soldiers.entries, carriers.entries] {
            assert!(entries.iter().any(|entry| entry.identity == soldier));
        }
        let races = listing.entries.iter().map(|entry| {
            let object_identity = entry.identity;
            let object = game_model.answer_query(&ObjectQuery { object_identity });
            object.and_then(|object| object.race)
        });
        assert!(races.into_iter().all(|race| race == Some(Race::Human)));
        assert!(!listing.groups.is_empty());
    }

    #[test]
    fn a_race_has_a_default_unit_of_the_roster() {
        let game_model = model_factory();
        let default_query = DefaultUnitQuery {
            race: Race::Human,
            modes: ModeSelection::EveryMode,
        };
        let visibility = UnitVisibility::default();

        let default_unit = game_model.answer_query(&default_query);
        let entries = game_model.answer_query(&UnitRosterQuery { visibility });

        let default_unit = default_unit.expect("the race has a default unit");
        assert!(entries.iter().any(|entry| entry.identity == default_unit));
    }

    #[test]
    fn a_hero_has_the_statistics_of_its_level() {
        let game_model = model_factory();
        let units = ["Hamg", "Edem", "Udea", "Nplh", "hfoo", "ugho", "zzzz"];

        let statistics = units.map(|text| {
            let unit_identity = ObjectIdentity::from(text);
            [1, 2].map(|hero_level| {
                game_model.answer_query(&UnitStatisticsQuery {
                    unit_identity,
                    hero_level,
                })
            })
        });

        let [[hero, next_hero], .., [worker, _], [absence, _]] = &statistics;
        let points = [hero, next_hero].map(|statistics| {
            let statistics = statistics.as_ref().expect("the hero is a unit");
            assert!(statistics.hero.is_some());
            statistics.hit_points
        });
        assert!(points[0] < points[1]);
        assert!(
            worker
                .as_ref()
                .is_some_and(|statistics| statistics.hero.is_none())
        );
        assert_eq!(*absence, None);
    }

    #[test]
    fn a_matchup_has_a_factor_and_a_strength() {
        let game_model = model_factory();
        let defense_types = [
            DefenseType::LightArmor,
            DefenseType::NormalArmor,
            DefenseType::Fortification,
        ];

        let matchups = defense_types.map(|defense_type| {
            game_model.answer_query(&MatchupQuery {
                attack_type: AttackType::PierceAttack,
                defense_type,
            })
        });

        let strengths = matchups.map(|matchup| matchup.strength);
        assert!(matchups[0].damage_factor > matchups[2].damage_factor);
        assert_eq!(strengths[0], MatchupStrength::Strength);
        assert_eq!(strengths[2], MatchupStrength::Weakness);
    }

    #[test]
    fn an_object_has_its_name_icon_race_and_mode() {
        let game_model = model_factory();
        let text = String::from("hfoo");
        let identity = game_model.answer_query(&IdentityQuery { text });
        let object_identity = identity.expect("the soldier is an object");

        let object = game_model.answer_query(&ObjectQuery { object_identity });
        let ability = game_model.answer_query(&ObjectQuery {
            object_identity: ObjectIdentity::from("AHbz"),
        });
        let absence = game_model.answer_query(&ObjectQuery {
            object_identity: ObjectIdentity::from("zzzz"),
        });

        let object = object.expect("the soldier is an object");
        assert_eq!(object.name.as_deref(), Some("Footman"));
        assert!(object.icon.is_some());
        assert_eq!(object.race, Some(Race::Human));
        assert_eq!(object.mode, Some(UnitMode::Melee));
        assert_eq!(ability.map(|ability| ability.mode), Some(None));
        assert_eq!(absence, None);
    }

    #[test]
    fn only_a_unit_has_a_profile() {
        let game_model = model_factory();
        let identities = ["Hamg", "hfoo", "AHbz"].map(ObjectIdentity::from);

        let profiles = identities
            .map(|unit_identity| game_model.answer_query(&UnitProfileQuery { unit_identity }));

        let [Some(hero), Some(soldier), None] = profiles else {
            panic!("an ability has no profile");
        };
        assert!(hero.has_hero_attributes);
        assert!(!hero.description.is_empty());
        assert_eq!(soldier.name, "Footman");
        assert!(!soldier.has_hero_attributes);
    }

    #[test]
    fn the_model_names_the_version_of_its_game() {
        let version = model_factory().answer_query(&VersionQuery);

        assert_eq!(version, Version::SUPPORTED_VERSION_TEXT);
    }
}
