use keybind_core_hotkey::AbilityIdentity;
use keybind_application::grid::TierSelection;
use super::model::HotkeyAltPositionPickerDialogBodyModel;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::GridEditorView;
use crate::services::customkeys::context::use_loaded_keys;
use crate::services::drag_state::context::use_drag_state;
use crate::services::grid_layout::context::use_grid_layout;
use dioxus::prelude::{use_signal};
use warcraft_core_identity::ObjectIdentity;
use keybind_core_slot::SlotIdentity;

pub(super) struct HotkeyAltPositionPickerDialogBodyPresentation {
    pub(super) explainer_text: String,
    pub(super) grid_config: GridEditorView,
}

pub(super) fn use_hotkey_alt_position_picker_dialog_body(
    props: &HotkeyAltPositionPickerDialogBodyModel,
) -> HotkeyAltPositionPickerDialogBodyPresentation {
    let loaded_keys = use_loaded_keys();
    let grid_layout = use_grid_layout();
    let drag_state = use_drag_state();
    let explainer_text = String::from(
        "Drag the off-state button to a different cell. Cells holding another ability are protected. Drops on top of them are rejected so the unit's primary layout stays intact.",
    );
    let object_id = props.object_id;
    let picker_selected_slot = use_signal::<Option<SlotIdentity>>(move || {
        Some(SlotIdentity::OffState {
            ability_identity: AbilityIdentity::from(object_id),
        })
    });
    let picker_selected_unit =
        use_signal::<Option<ObjectIdentity>>(|| Some(ObjectIdentity::default()));
    let picker_selected_research = use_signal::<bool>(|| false);
    let picker_uproot_selection = use_signal::<bool>(|| false);
    let picker_tier_overrides = use_signal(TierSelection::default);
    let update_hotkeys_on_move = use_signal(|| true);
    let hotkey_assign_request = use_signal(|| false);
    let restrict_draggable: Vec<SlotIdentity> = vec![SlotIdentity::OffState {
        ability_identity: AbilityIdentity::from(object_id),
    }];
    let grid_config = GridEditorView {
        heading: "Off-state position",
        slot_ids: props.picker_slots.clone(),
        loaded_keys,
        selected_slot: picker_selected_slot,
        selected_unit: picker_selected_unit,
        selected_from_research: picker_selected_research,
        uproot_selection: picker_uproot_selection,
        tier_overrides: picker_tier_overrides,
        dragging_slot: drag_state.dragging_slot(),
        drop_target_tile: drag_state.drop_target_tile(),
        drag_follower: drag_state.drag_follower(),
        grid_layout,
        update_hotkeys_on_move,
        hotkey_assign_request,
        prevent_swap_on_drop: true,
        restrict_draggable_to: restrict_draggable,
        host_unit_id: ObjectIdentity::default(),
    };
    HotkeyAltPositionPickerDialogBodyPresentation {
        explainer_text,
        grid_config,
    }
}
