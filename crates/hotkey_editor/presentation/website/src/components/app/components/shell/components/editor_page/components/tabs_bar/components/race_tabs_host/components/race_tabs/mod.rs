mod model;
mod presentation;
mod view;

pub use view::RaceTabsView;
mod style;

use crate::components::app::components::shell::components::race_tab_banner::RaceTabBanner;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RaceTabsModel;
use presentation::RaceTabsPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RaceTabs(props: RaceTabsView) -> Element {
    let model = RaceTabsModel::from(&props);
    let RaceTabsPresentation { tabs } = RaceTabsPresentation::from(&model);
    rsx! {
        nav {
            class: CLASS,
            for tab in tabs {
                RaceTabBanner {
                    race: tab.race,
                    activity: tab.activity,
                    label: tab.label,
                    click_handler: tab.click_handler,
                    key_press_handler: tab.key_press_handler,
                }
            }
        }
    }
}

assert_component!(RaceTabs);
