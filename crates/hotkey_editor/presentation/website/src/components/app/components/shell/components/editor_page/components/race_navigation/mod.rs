mod presentation;
mod style;

use crate::components::app::components::shell::components::race_tab_banner::RaceTabBanner;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_mobile_race_navigation_items;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RaceNavigation() -> Element {
    let race_items = use_mobile_race_navigation_items();
    rsx! {
        nav {
            class: CLASS,
            aria_label: "Races",
            for item in race_items {
                RaceTabBanner {
                    key: "{item.key}",
                    race: item.race,
                    activity: item.activity,
                    label: item.label,
                    click_handler: item.click_handler,
                    key_press_handler: item.key_press_handler,
                }
            }
        }
    }
}

assert_component!(RaceNavigation);
