pub mod components;
mod model;
mod view;

pub use view::HotkeyOverrideHeaderView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use components::current_hotkey_slot::CurrentHotkeySlot;
use components::hotkey_override_header_text::HotkeyOverrideHeaderText;
use style::CLASS;
use tw_macro::assert_component;

use model::HotkeyOverrideHeaderModel;

#[component]
pub fn HotkeyOverrideHeader(props: HotkeyOverrideHeaderView) -> Element {
    let model = HotkeyOverrideHeaderModel::from(&props);
    let HotkeyOverrideHeaderModel {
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
    } = model;
    rsx! {
        div {
            class: CLASS,
            HotkeyOverrideHeaderText {
                name_text,
                object_identity,
            }
            CurrentHotkeySlot {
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
            }
        }
    }
}

assert_component!(HotkeyOverrideHeader);
