pub mod components;
mod model;
mod presentation;
mod style;

use crate::components::app::components::shell::components::race_tab_banner::components::tab_input::TabInputView;
use components::active_accent::ActiveAccent;
use components::race_tab::RaceTab;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RaceTabStateModel;
use presentation::RaceTabStatePresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RaceTabState(props: TabInputView) -> Element {
    let model = RaceTabStateModel::from(&props);
    let RaceTabStatePresentation {
        label,
        click_handler,
        key_press_handler,
        accent_concealment,
    } = RaceTabStatePresentation::from(&model);
    rsx! {
        div {
            class: CLASS,
            RaceTab {
                label,
                click_handler,
                key_press_handler,
            }
            ActiveAccent {
                concealment: accent_concealment,
            }
        }
    }
}

assert_component!(RaceTabState);
