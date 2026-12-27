pub mod components;
mod model;
mod view;

pub use view::PagerCardHostView;
mod style;

use components::pager_card_race_theme::PagerCardRaceTheme;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PagerCardHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PagerCardHost(props: PagerCardHostModel) -> Element {
    let unit_id = props.unit_id;
    rsx! {
        div {
            class: CLASS,
            PagerCardRaceTheme {
                unit_id,
            }
        }
    }
}

assert_component!(PagerCardHost);
