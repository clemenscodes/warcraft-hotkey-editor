use crate::race::Race;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum RaceSelection {
    #[default]
    EveryRace,
    Races {
        races: BTreeSet<Race>,
    },
}

impl Layer for RaceSelection {
    type Layer = ApplicationLayer;
}

impl From<Race> for RaceSelection {
    fn from(race: Race) -> Self {
        Self::from_iter([race])
    }
}

impl FromIterator<Race> for RaceSelection {
    fn from_iter<Races: IntoIterator<Item = Race>>(races: Races) -> Self {
        let races = races.into_iter().collect();
        Self::Races { races }
    }
}

impl RaceSelection {
    pub fn has_race(&self, race: Option<Race>) -> bool {
        match self {
            Self::EveryRace => true,
            Self::Races { races } => race.is_some_and(|race| races.contains(&race)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_selection_has_every_race_and_an_object_without_one() {
        let selection = RaceSelection::default();

        let has_race = selection.has_race(None);

        assert!(has_race);
        assert!(
            Race::RACES
                .iter()
                .all(|race| selection.has_race(Some(*race)))
        );
        assert_eq!(selection, RaceSelection::EveryRace);
    }

    #[test]
    fn a_selection_of_a_race_has_neither_another_race_nor_an_object_without_one() {
        let selection = RaceSelection::from(Race::NightElf);

        let has_race = selection.has_race(Some(Race::NightElf));

        assert!(has_race);
        assert!(!selection.has_race(Some(Race::Human)));
        assert!(!selection.has_race(None));
    }

    #[test]
    fn a_selection_contains_several_races() {
        let races = [Race::Human, Race::Undead];

        let selection = RaceSelection::from_iter(races);

        assert!(selection.has_race(Some(Race::Human)));
        assert!(selection.has_race(Some(Race::Undead)));
        assert!(!selection.has_race(Some(Race::Orc)));
    }

    #[test]
    fn a_selection_of_no_race_has_no_race() {
        let races: [Race; 0] = [];

        let selection = RaceSelection::from_iter(races);

        assert!(!selection.has_race(Some(Race::Human)));
    }
}
