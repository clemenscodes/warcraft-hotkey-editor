mod model;
mod style;
mod view;

pub use view::RaceScopeBadgeView;

use crate::components::app::components::shell::components::race_tab_banner::RaceTabBanner;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RaceScopeBadgeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RaceScopeBadge(props: RaceScopeBadgeView) -> Element {
    let model = RaceScopeBadgeModel::from(&props);
    let RaceScopeBadgeModel {
        race,
        activity,
        label,
        click_handler,
        key_press_handler,
    } = model;
    rsx! {
        div {
            class: CLASS,
            RaceTabBanner {
                race,
                activity,
                label,
                click_handler,
                key_press_handler,
            }
        }
    }
}

assert_component!(RaceScopeBadge);
