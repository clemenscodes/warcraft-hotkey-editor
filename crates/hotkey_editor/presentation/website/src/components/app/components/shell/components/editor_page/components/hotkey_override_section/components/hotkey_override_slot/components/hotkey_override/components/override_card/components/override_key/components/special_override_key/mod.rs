mod model;
mod view;

pub use view::SpecialOverrideKeyView;
mod style;

use crate::components::app::components::shell::components::editable_keycap::EditableKeycap;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SpecialOverrideKeyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SpecialOverrideKey(props: SpecialOverrideKeyView) -> Element {
    let model = SpecialOverrideKeyModel::from(&props);
    let SpecialOverrideKeyModel {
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

assert_component!(SpecialOverrideKey);
