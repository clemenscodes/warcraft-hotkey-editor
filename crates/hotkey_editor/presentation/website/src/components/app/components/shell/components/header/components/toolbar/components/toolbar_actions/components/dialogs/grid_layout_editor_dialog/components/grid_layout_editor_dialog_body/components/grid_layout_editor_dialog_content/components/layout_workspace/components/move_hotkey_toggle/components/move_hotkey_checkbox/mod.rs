mod model;
mod view;

pub use view::MoveHotkeyCheckboxView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MoveHotkeyCheckboxModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MoveHotkeyCheckbox(props: MoveHotkeyCheckboxView) -> Element {
    let model = MoveHotkeyCheckboxModel::from(&props);
    let check_state = model.check_state;
    let change_handler = model.toggle_handler;
    rsx! {
        input {
            class: CLASS,
            r#type: "checkbox",
            "aria-label": "Update hotkeys when moving abilities",
            checked: check_state,
            onchange: change_handler,
        }
    }
}

assert_component!(MoveHotkeyCheckbox);
