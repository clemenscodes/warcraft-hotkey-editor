pub mod components;
mod model;
mod presentation;
mod style;
mod view;

pub use view::RaceScopePanelView;

use components::race_scope_badge::RaceScopeBadge;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RaceScopePanelModel;
use presentation::use_race_scope_panel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RaceScopePanel(props: RaceScopePanelView) -> Element {
    let model = RaceScopePanelModel::from(&props);
    let departure_state = model.departure_state;
    let race_choices = use_race_scope_panel();
    rsx! {
        div {
            class: CLASS,
            role: "group",
            aria_label: "Races to search",
            aria_hidden: departure_state,
            for choice in race_choices {
                RaceScopeBadge {
                    key: "{choice.key}",
                    race: choice.race,
                    activity: choice.activity,
                    label: choice.label,
                    click_handler: choice.click_handler,
                    key_press_handler: choice.key_press_handler,
                }
            }
        }
    }
}

assert_component!(RaceScopePanel);
