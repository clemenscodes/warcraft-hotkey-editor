use dioxus::prelude::use_memo;
use warcraft_api::{Race, WarcraftApi};

use super::model::PagerCardRaceThemeModel;

pub(super) fn use_pager_card_race_theme(props: &PagerCardRaceThemeModel) -> Race {
    let unit_id = props.unit_id;
    let race_memo = use_memo(move || {
        let api = WarcraftApi::default();
        let unit_view = api.unit().get(unit_id);
        let resolved_race = unit_view.and_then(|unit| unit.race());
        resolved_race.unwrap_or(Race::Neutral)
    });
    race_memo()
}
