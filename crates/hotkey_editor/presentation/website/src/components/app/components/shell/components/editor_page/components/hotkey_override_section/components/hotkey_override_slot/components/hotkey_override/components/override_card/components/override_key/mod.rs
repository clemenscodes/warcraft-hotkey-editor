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
pub fn OverrideKey(props: OverrideKeyView) -> Element {
    let model = OverrideKeyModel::from(&props);
    let OverrideKeyModel {
        label,
        edit_state,
        special_state,
        title,
        activate_handler,
    } = model;
    let state = if edit_state {
        EditableKeycapState::EditState
    } else {
        EditableKeycapState::Idleness
    };
    if special_state {
        rsx! {
            SpecialOverrideKey {
                label,
                state,
                title,
                activate_handler,
            }
        }
    } else {
        rsx! {
            NormalOverrideKey {
                label,
                state,
                title,
                activate_handler,
            }
        }
    }
}

assert_component!(OverrideKey);
