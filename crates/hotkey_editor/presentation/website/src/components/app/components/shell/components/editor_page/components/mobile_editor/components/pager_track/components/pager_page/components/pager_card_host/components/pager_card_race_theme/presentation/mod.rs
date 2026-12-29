use crate::services::editor::model::use_editor_model;
use dioxus::prelude::ReadableExt;
use dioxus::prelude::use_memo;
use hotkey_editor_application::race::Race;

use super::model::PagerCardRaceThemeModel;

pub(super) fn use_pager_card_race_theme(props: &PagerCardRaceThemeModel) -> Race {
    let editor_model = use_editor_model();
    let unit_identity = props.unit_identity;
    let race_memo = use_memo(move || {
        let object = editor_model.read().maybe_object(unit_identity);
        let resolved_race = object.and_then(|object| object.race);
        resolved_race.unwrap_or(Race::Neutral)
    });
    race_memo()
}
