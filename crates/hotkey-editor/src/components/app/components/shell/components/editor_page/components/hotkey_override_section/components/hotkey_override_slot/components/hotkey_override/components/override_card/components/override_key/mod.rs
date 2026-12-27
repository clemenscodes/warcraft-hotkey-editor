pub mod components;
mod model;
mod view;

pub use view::OverrideKeyView;

use crate::components::app::components::shell::components::editable_keycap::EditableKeycapState;
use components::normal_override_key::NormalOverrideKey;
use components::special_override_key::SpecialOverrideKey;
use dioxus::prelude::{Element, component, rsx};
use model::OverrideKeyModel;
use tw_macro::assert_component;

#[component]
pub fn OverrideKey(props: OverrideKeyModel) -> Element {
    let OverrideKeyModel {
        label,
        edit_state,
        is_special,
        title,
        on_activate,
    } = props;
    let state = if edit_state {
        EditableKeycapState::Editing
    } else {
        EditableKeycapState::Idle
    };
    if is_special {
        rsx! {
            SpecialOverrideKey {
                label,
                state,
                title,
                on_activate,
            }
        }
    } else {
        rsx! {
            NormalOverrideKey {
                label,
                state,
                title,
                on_activate,
            }
        }
    }
}

assert_component!(OverrideKey);
