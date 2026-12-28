pub mod components;
mod model;
mod view;

pub use view::CompanionSwitchView;
mod style;

use crate::components::app::components::shell::components::search_dialog_body::components::search_dialog_filters::components::filter_switch::FilterSwitch;
use components::switch_label::SwitchLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CompanionSwitchModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CompanionSwitch(props: CompanionSwitchView) -> Element {
    let model = CompanionSwitchModel::from(&props);
    let label = model.label;
    let popover_text = model.popover_text;
    let switch_state = model.switch_state;
    let click_handler = model.click_handler;
    rsx! {
        div {
            class: CLASS,
            SwitchLabel {
                text: label,
                popover_text,
            }
            FilterSwitch {
                switch_state,
                click_handler,
            }
        }
    }
}

assert_component!(CompanionSwitch);
