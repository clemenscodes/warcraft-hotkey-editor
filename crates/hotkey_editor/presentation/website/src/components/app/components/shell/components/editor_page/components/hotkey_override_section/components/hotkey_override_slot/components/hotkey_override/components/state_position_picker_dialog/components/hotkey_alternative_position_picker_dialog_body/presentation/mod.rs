use hotkey_editor_application::grid::GridBehavior;
use hotkey_editor_application::hotkey::AbilityIdentity;
use hotkey_editor_application::grid::TierSelection;
use super::model::HotkeyAlternativePositionPickerDialogBodyModel;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::GridEditorView;
use crate::services::custom_keys::context::use_loaded_keys;
use crate::services::drag_state::context::use_drag_state;
use crate::services::grid_layout::context::use_grid_layout;
use dioxus::prelude::{use_signal};
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;

pub(super) struct HotkeyAlternativePositionPickerDialogBodyPresentation {
    pub(super) glossary_text: String,
    pub(super) grid_configuration: GridEditorView,
}

pub(super) fn use_hotkey_alternative_position_picker_dialog_body(
    props: &HotkeyAlternativePositionPickerDialogBodyModel,
) -> HotkeyAlternativePositionPickerDialogBodyPresentation {
    let loaded_keys = use_loaded_keys();
    let grid_layout = use_grid_layout();
    let drag_state = use_drag_state();
    let glossary_text = String::from(
        "Drag the off-state button to a different cell. Cells with another ability are protected. Drops on top of them are rejected so the unit's primary layout stays intact.",
    );
    let object_identity = props.object_identity;
    let picker_selected_slot = use_signal::<Option<SlotIdentity>>(move || {
        Some(SlotIdentity::OffState {
            ability_identity: AbilityIdentity::from(object_identity),
        })
    });
    let picker_selected_unit = use_signal::<Option<ObjectIdentity>>(|| {
        Some(ObjectIdentity::default())
    });
    let picker_selected_research = use_signal::<bool>(|| false);
    let picker_uproot_selection = use_signal::<bool>(|| false);
    let picker_tier_overrides = use_signal(TierSelection::default);
    let hotkey_update_state = use_signal(|| true);
    let hotkey_assign_request = use_signal(|| false);
    let draggable_restriction: Vec<SlotIdentity> = vec![SlotIdentity::OffState {
        ability_identity: AbilityIdentity::from(object_identity),
    }];
    let grid_configuration = GridEditorView {
        behavior: GridBehavior::default(),
        heading: "Off-state position",
        slot_identities: props.picker_slots.clone(),
        loaded_keys,
        selected_slot: picker_selected_slot,
        selected_unit: picker_selected_unit,
        research_selection: picker_selected_research,
        uproot_selection: picker_uproot_selection,
        tier_overrides: picker_tier_overrides,
        dragging_slot: drag_state.dragging_slot(),
        drop_target_tile: drag_state.drop_target_tile(),
        drag_follower: drag_state.drag_follower(),
        grid_layout,
        hotkey_update_state,
        hotkey_assign_request,
        swap_restriction: true,
        draggable_restriction,
        host_unit_identity: ObjectIdentity::default(),
    };
    HotkeyAlternativePositionPickerDialogBodyPresentation {
        glossary_text,
        grid_configuration,
    }
}
