mod model;
mod view;

pub use view::MoveHotkeyCheckboxView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MoveHotkeyCheckboxModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MoveHotkeyCheckbox(props: MoveHotkeyCheckboxModel) -> Element {
    let check_state = props.check_state;
    let onchange = props.on_toggle;
    rsx! {
        input {
            class: CLASS,
            r#type: "checkbox",
            "aria-label": "Update hotkeys when moving abilities",
            checked: check_state,
            onchange,
        }
    }
}

assert_component!(MoveHotkeyCheckbox);
