pub mod components;
mod data;
mod model;
mod view;

pub use view::MoveHotkeyToggleView;
mod style;

use components::move_hotkey_checkbox::MoveHotkeyCheckbox;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MoveHotkeyToggleModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MoveHotkeyToggle(props: MoveHotkeyToggleView) -> Element {
    let model = MoveHotkeyToggleModel::from(&props);
    let check_state = model.check_state;
    let toggle_handler = model.toggle_handler;
    let label = data::LABEL;
    rsx! {
        label {
            class: CLASS,
            MoveHotkeyCheckbox {
                check_state,
                toggle_handler,
            }
            {label}
        }
    }
}

assert_component!(MoveHotkeyToggle);
