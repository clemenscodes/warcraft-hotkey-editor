use super::data;
use crate::components::app::components::shell::components::search_dialog_body::components::search_dialog_filters::components::segmented_control::SegmentChoice;
use crate::services::editor::state::context::use_editor_state;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt};
use hotkey_editor_application::unit::UnitMode;
use hotkey_editor_application::unit::mode::selection::ModeSelection;

pub(super) fn use_mode_group() -> Vec<SegmentChoice> {
    let navigation = use_view_navigation();
    let editor = use_editor_state();
    let selected_slot = editor.selected_slot();
    let unit_modes = navigation.unit_modes();
    let current_value = *unit_modes.read();
    let melee = ModeSelection::from(UnitMode::Melee);
    let campaign = ModeSelection::from(UnitMode::Campaign);
    let both_choice = ModeSelection::EveryMode;
    let melee_activity = current_value == melee;
    let campaign_activity = current_value == campaign;
    let both_mode_activity = current_value == both_choice;
    let melee_handler = EventHandler::new(move |_event: MouseEvent| {
        navigation.set_unit_modes(melee, selected_slot);
    });
    let campaign_handler = EventHandler::new(move |_event: MouseEvent| {
        navigation.set_unit_modes(campaign, selected_slot);
    });
    let both_mode_handler = EventHandler::new(move |_event: MouseEvent| {
        navigation.set_unit_modes(both_choice, selected_slot);
    });
    let melee_choice = SegmentChoice {
        key: "melee",
        label: data::MELEE,
        activity: melee_activity,
        pick_handler: melee_handler,
    };
    let campaign_choice = SegmentChoice {
        key: "campaign",
        label: data::CAMPAIGN,
        activity: campaign_activity,
        pick_handler: campaign_handler,
    };
    let both_choice = SegmentChoice {
        key: "both",
        label: data::BOTH_CHOICE,
        activity: both_mode_activity,
        pick_handler: both_mode_handler,
    };
    vec![melee_choice, campaign_choice, both_choice]
}
