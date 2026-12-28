pub mod components;
mod presentation;
mod style;

use components::race_tabs::RaceTabs;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{RaceTabsHostPresentation, use_race_tabs_host};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RaceTabsHost() -> Element {
    let RaceTabsHostPresentation {
        active_race,
        select_handler,
    } = use_race_tabs_host();
    rsx! {
        div {
            class: CLASS,
            RaceTabs {
                active_race,
                select_handler,
            }
        }
    }
}

assert_component!(RaceTabsHost);
