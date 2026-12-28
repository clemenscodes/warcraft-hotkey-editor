mod model;
mod style;

use crate::components::app::components::shell::components::race_tab_banner::components::race_tab_state::RaceTabState;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::NightelfRaceTabModel;
use crate::components::app::components::shell::components::race_tab_banner::components::tab_input::TabInputView;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn NightelfRaceTab(props: TabInputView) -> Element {
    let model = NightelfRaceTabModel::from(&props);
    let activity = model.activity;
    let label = model.label;
    let click_handler = model.click_handler;
    let key_press_handler = model.key_press_handler;
    rsx! {
        div {
            class: CLASS,
            RaceTabState {
                activity,
                label,
                click_handler,
                key_press_handler,
            }
        }
    }
}

assert_component!(NightelfRaceTab);
