use crate::services::game_reference::use_game_reference;
use dioxus::prelude::ReadableExt;
use dioxus::prelude::use_memo;
use warcraft_core_race::Race;

use super::model::PagerCardRaceThemeModel;

pub(super) fn use_pager_card_race_theme(props: &PagerCardRaceThemeModel) -> Race {
    let game_reference = use_game_reference();
    let unit_identity = props.unit_identity;
    let race_memo = use_memo(move || {
        let reference_guard = game_reference.read();
        let object = reference_guard.catalog().maybe_object(unit_identity);
        let resolved_race = object.and_then(|object| object.maybe_race());
        resolved_race.unwrap_or(Race::Neutral)
    });
    race_memo()
}
