pub mod components;
mod model;
mod style;
mod view;

pub use view::FilterSwitchView;

use components::filter_switch_knob::FilterSwitchKnob;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FilterSwitchModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FilterSwitch(props: FilterSwitchView) -> Element {
    let model = FilterSwitchModel::from(&props);
    let FilterSwitchModel {
        switch_state,
        click_handler,
    } = model;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_pressed: switch_state,
            aria_label: "Toggle",
            onclick: click_handler,
            FilterSwitchKnob {}
        }
    }
}

assert_component!(FilterSwitch);
