pub mod components;
mod model;
mod view;

pub use view::UpgradeSectionHeaderView;
mod style;

use components::upgrade_section_header_label_column::UpgradeSectionHeaderLabelColumn;
use crate::components::app::components::shell::components::editor_page::components::hotkey_override_section::components::hotkey_override_slot::components::hotkey_override::components::hotkey_override_card::components::card_icon_button_host::CardIconButtonHost;
use crate::components::app::components::shell::components::editor_page::components::hotkey_override_section::components::hotkey_override_slot::components::hotkey_override::components::hotkey_override_card::components::override_key::OverrideKey;
use crate::components::app::components::shell::components::icons::ICON_CROSSHAIR;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UpgradeSectionHeaderModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UpgradeSectionHeader(props: UpgradeSectionHeaderModel) -> Element {
    let UpgradeSectionHeaderModel {
        hotkey_label,
        edit_state,
        is_special,
        on_position_click,
        on_hotkey_activate,
    } = props;
    let label_text = Some(String::from("Upgraded form"));
    let position_title =
        String::from("Pick where the upgraded-form button appears on the command card");
    let hotkey_title = String::from("Hotkey for the upgraded form");
    rsx! {
        div {
            class: CLASS,
            UpgradeSectionHeaderLabelColumn {
                text: label_text,
            }
            CardIconButtonHost {
                icon: ICON_CROSSHAIR,
                title: position_title,
                aria_label: "Edit upgraded-form button position",
                on_click: on_position_click,
            }
            OverrideKey {
                label: hotkey_label,
                edit_state,
                is_special,
                title: hotkey_title,
                on_activate: on_hotkey_activate,
            }
        }
    }
}

assert_component!(UpgradeSectionHeader);
