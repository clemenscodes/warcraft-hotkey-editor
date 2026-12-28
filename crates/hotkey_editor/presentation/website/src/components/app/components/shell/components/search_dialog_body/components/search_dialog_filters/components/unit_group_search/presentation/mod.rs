use super::data;
use crate::components::app::components::shell::components::search_dialog_body::components::search_dialog_filters::components::segmented_control::SegmentChoice;
use crate::services::editor_state::context::use_editor_state;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt, WritableExt};
use warcraft_application::unit::filter::search::SearchField;

pub(super) fn use_unit_group_search() -> Vec<SegmentChoice> {
    let mut search_field = use_editor_state().search_field();
    let current_value = *search_field.read();
    let name_activity = current_value == SearchField::UnitName;
    let ability_state = current_value == SearchField::Ability;
    let name_handler = EventHandler::new(move |_event: MouseEvent| {
        search_field.set(SearchField::UnitName);
    });
    let ability_handler = EventHandler::new(move |_event: MouseEvent| {
        search_field.set(SearchField::Ability);
    });
    let name_choice = SegmentChoice {
        key: "name",
        label: data::NAME,
        activity: name_activity,
        pick_handler: name_handler,
    };
    let ability_choice = SegmentChoice {
        key: "ability",
        label: data::ABILITY,
        activity: ability_state,
        pick_handler: ability_handler,
    };
    vec![name_choice, ability_choice]
}
