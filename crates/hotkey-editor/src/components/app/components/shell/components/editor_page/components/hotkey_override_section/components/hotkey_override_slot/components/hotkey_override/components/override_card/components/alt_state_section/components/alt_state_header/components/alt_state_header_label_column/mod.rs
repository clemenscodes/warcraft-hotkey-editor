mod model;
mod view;

pub use view::AltStateHeaderLabelColumnView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::hotkey_override_section::components::hotkey_override_slot::components::hotkey_override::components::override_card::components::state_label::StateLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AltStateHeaderLabelColumnModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AltStateHeaderLabelColumn(props: AltStateHeaderLabelColumnModel) -> Element {
    let AltStateHeaderLabelColumnModel { text } = props;
    rsx! {
        div {
            class: CLASS,
            StateLabel {
                text,
            }
        }
    }
}

assert_component!(AltStateHeaderLabelColumn);
