mod model;
mod view;

pub use view::AlternativeStateHeaderLabelColumnView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::hotkey_override_section::components::hotkey_override_slot::components::hotkey_override::components::override_card::components::state_label::StateLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AlternativeStateHeaderLabelColumnModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AlternativeStateHeaderLabelColumn(props: AlternativeStateHeaderLabelColumnView) -> Element {
    let model = AlternativeStateHeaderLabelColumnModel::from(&props);
    let AlternativeStateHeaderLabelColumnModel { text } = model;
    rsx! {
        div {
            class: CLASS,
            StateLabel {
                text,
            }
        }
    }
}

assert_component!(AlternativeStateHeaderLabelColumn);
