mod error;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use error::RaceError;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Race {
    Human,
    NightElf,
    Orc,
    Undead,
    Neutral,
}

impl Layer for Race {
    type Layer = ApplicationLayer;
}

impl Race {
    pub const RACES: [Self; 5] = [
        Self::Human,
        Self::Orc,
        Self::NightElf,
        Self::Undead,
        Self::Neutral,
    ];

    pub fn slug(&self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::Orc => "orc",
            Self::NightElf => "nightelf",
            Self::Undead => "undead",
            Self::Neutral => "neutral",
        }
    }
}

impl TryFrom<&str> for Race {
    type Error = RaceError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        let lowercase_text = text.to_lowercase();
        match lowercase_text.trim() {
            "human" => Ok(Self::Human),
            "orc" => Ok(Self::Orc),
            "nightelf" | "night elf" => Ok(Self::NightElf),
            "undead" => Ok(Self::Undead),
            "neutral" => Ok(Self::Neutral),
            _ => Err(RaceError::from(text)),
        }
    }
}

impl fmt::Display for Race {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Human => "Human",
            Self::Orc => "Orc",
            Self::NightElf => "Night Elf",
            Self::Undead => "Undead",
            Self::Neutral => "Neutral",
        };
        formatter.write_str(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn every_race_is_made_of_its_slug() {
        let slugs = Race::RACES.map(|race| race.slug());

        let races = slugs.map(Race::try_from);

        assert_eq!(races, Race::RACES.map(Ok));
    }

    #[test]
    fn a_race_is_made_of_its_name_in_any_case_and_with_spaces_around_it() {
        let text = " Night Elf ";

        let race = Race::try_from(text);

        assert_eq!(race, Ok(Race::NightElf));
    }

    #[test]
    fn a_text_that_names_no_race_is_an_error() {
        let text = "Naga";

        let race = Race::try_from(text);

        assert_eq!(race, Err(RaceError::from("Naga")));
    }

    #[test]
    fn the_races_are_in_the_order_of_the_game_and_read_as_their_names() {
        let names = Race::RACES.map(|race| race.to_string());

        assert_eq!(names, ["Human", "Orc", "Night Elf", "Undead", "Neutral"]);
    }
}
