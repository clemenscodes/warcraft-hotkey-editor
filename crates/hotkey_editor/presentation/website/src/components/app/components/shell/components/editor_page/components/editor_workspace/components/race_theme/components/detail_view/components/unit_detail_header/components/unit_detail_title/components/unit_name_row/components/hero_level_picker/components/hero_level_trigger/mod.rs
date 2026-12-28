pub mod components;
mod model;
mod view;

pub use view::HeroLevelTriggerView;

use components::closed_hero_level_trigger::ClosedHeroLevelTrigger;
use components::open_hero_level_trigger::OpenHeroLevelTrigger;
use dioxus::prelude::{Element, component, rsx};
use model::HeroLevelTriggerModel;
use tw_macro::assert_component;

#[component]
pub fn HeroLevelTrigger(props: HeroLevelTriggerView) -> Element {
    let model = HeroLevelTriggerModel::from(&props);
    let text = model.text;
    let click_handler = model.click_handler;
    if model.open_state {
        rsx! {
            OpenHeroLevelTrigger {
                text,
                click_handler,
            }
        }
    } else {
        rsx! {
            ClosedHeroLevelTrigger {
                text,
                click_handler,
            }
        }
    }
}

assert_component!(HeroLevelTrigger);
