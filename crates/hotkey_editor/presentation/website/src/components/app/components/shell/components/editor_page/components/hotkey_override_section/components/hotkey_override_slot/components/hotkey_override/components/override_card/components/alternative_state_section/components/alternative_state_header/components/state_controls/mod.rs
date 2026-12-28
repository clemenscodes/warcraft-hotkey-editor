mod model;
mod view;

pub use view::StateControlsView;

use crate::components::app::components::shell::components::icons::ICON_CROSSHAIR;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;

use crate::components::app::components::shell::components::editor_page::components::hotkey_override_section::components::hotkey_override_slot::components::hotkey_override::components::override_card::components::card_icon_button_host::CardIconButtonHost;

use crate::components::app::components::shell::components::editor_page::components::hotkey_override_section::components::hotkey_override_slot::components::hotkey_override::components::override_card::components::override_key::OverrideKey;

use model::StateControlsModel;

#[component]
pub fn StateControls(props: StateControlsView) -> Element {
    let model = StateControlsModel::from(&props);
    let StateControlsModel {
        hotkey_label,
        edit_state,
        special_state,
        position_click_handler,
        hotkey_activate_handler,
    } = model;
    let position_title = String::from(
        "Pick where the off-state button appears on the command card",
    );
    let hotkey_title = String::from("Hotkey for the off state (writes Unhotkey)");
    rsx! {
        CardIconButtonHost {
                icon: ICON_CROSSHAIR,
            title: position_title,
            accessible_label: "Edit off-state button position",
            click_handler: position_click_handler,
        }
        OverrideKey {
            label: hotkey_label,
            edit_state,
            special_state,
            title: hotkey_title,
            activate_handler: hotkey_activate_handler,
        }
    }
}

assert_component!(StateControls);
