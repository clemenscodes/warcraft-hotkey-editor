mod model;
mod view;

pub use view::NormalOverrideKeyView;
mod style;

use crate::components::app::components::shell::components::editable_keycap::EditableKeycap;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::NormalOverrideKeyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn NormalOverrideKey(props: NormalOverrideKeyView) -> Element {
    let model = NormalOverrideKeyModel::from(&props);
    let NormalOverrideKeyModel {
        label,
        state,
        title,
        activate_handler,
    } = model;
    rsx! {
        button {
            class: CLASS,
            title,
            onclick: move |_event| activate_handler.call(()),
            EditableKeycap {
                label,
                state,
            }
        }
    }
}

assert_component!(NormalOverrideKey);
