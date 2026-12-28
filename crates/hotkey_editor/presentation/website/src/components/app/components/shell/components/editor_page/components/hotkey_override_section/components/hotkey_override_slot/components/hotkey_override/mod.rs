pub mod components;
mod model;
mod presentation;
mod view;

pub use view::HotkeyOverrideView;
mod state;

use dioxus::prelude::{Element, component, rsx};

use components::hotkey_picker_dialog::HotkeyPickerDialog;
use components::override_card::OverrideCard;
use components::state_position_picker_dialog::StatePositionPickerDialog;
use components::upgrade_position_picker_dialog::UpgradePositionPickerDialog;
use model::{HotkeyOverrideModel, HotkeyOverridePresentation};
use presentation::use_hotkey_override;
use tw_macro::assert_component;

#[component]
pub fn HotkeyOverride(props: HotkeyOverrideView) -> Element {
    let model = HotkeyOverrideModel::from(&props);
    let HotkeyOverridePresentation {
        name_text,
        object_identity,
        hotkey_field_visibility,
        hotkey_label,
        hotkey_edit_state,
        token_specialty,
        hotkey_activate_handler,
        research_field_visibility,
        research_label,
        research_edit_state,
        research_token_specialty,
        research_activate_handler,
        information_state,
        alternative_name_text,
        alternative_control_visibility,
        alternative_hotkey_label,
        alternative_hotkey_edit_state,
        alternative_token_specialty,
        hotkey_alternative_position_click_handler,
        alternative_hotkey_activate_handler,
        upgrade_visibility,
        upgrade_hotkey_label,
        upgrade_edit_state,
        upgrade_token_specialty,
        hotkey_upgrade_position_click_handler,
        upgrade_hotkey_activate_handler,
        tier_selector_visibility,
        tier_label,
        previous_tier_handler,
        next_tier_handler,
        key_picker_visibility,
        picker_title,
        picker_rows,
        pick_handler,
        close_handler,
        alternative_display_name,
        alternative_picker_slots,
        alternative_open_state,
        alternative_open_change_handler,
        upgrade_unit_identity,
        upgrade_display_name,
        upgrade_picker_slots,
        upgrade_open_state,
        upgrade_open_change_handler,
    } = use_hotkey_override(&model);
    rsx! {
        OverrideCard {
            name_text,
            object_identity,
            hotkey_field_visibility,
            hotkey_label,
            hotkey_edit_state,
            token_specialty,
            hotkey_activate_handler,
            research_field_visibility,
            research_label,
            research_edit_state,
            research_token_specialty,
            research_activate_handler,
            information_state,
            alternative_name_text,
            alternative_control_visibility,
            alternative_hotkey_label,
            alternative_hotkey_edit_state,
            alternative_token_specialty,
            hotkey_alternative_position_click_handler,
            alternative_hotkey_activate_handler,
            upgrade_visibility,
            upgrade_hotkey_label,
            upgrade_edit_state,
            upgrade_token_specialty,
            hotkey_upgrade_position_click_handler,
            upgrade_hotkey_activate_handler,
            tier_selector_visibility,
            tier_label,
            previous_tier_handler,
            next_tier_handler,
        }
        HotkeyPickerDialog {
            visibility: key_picker_visibility,
            title: picker_title,
            rows: picker_rows,
            pick_handler,
            close_handler,
        }
        StatePositionPickerDialog {
            object_identity,
            display_name: alternative_display_name,
            picker_slots: alternative_picker_slots,
            open_state: alternative_open_state,
            open_change_handler: alternative_open_change_handler,
        }
        UpgradePositionPickerDialog {
            upgrade_unit_identity,
            display_name: upgrade_display_name,
            picker_slots: upgrade_picker_slots,
            open_state: upgrade_open_state,
            open_change_handler: upgrade_open_change_handler,
        }
    }
}

assert_component!(HotkeyOverride);
