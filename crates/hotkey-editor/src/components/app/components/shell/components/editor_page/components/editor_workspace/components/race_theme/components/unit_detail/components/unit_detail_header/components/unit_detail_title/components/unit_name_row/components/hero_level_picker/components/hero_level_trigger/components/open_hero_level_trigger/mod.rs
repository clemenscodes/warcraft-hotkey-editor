pub mod components;
mod model;
mod view;

pub use view::OpenHeroLevelTriggerView;
mod style;

use super::hero_level_trigger_label::HeroLevelTriggerLabel;
use super::hero_level_trigger_number::HeroLevelTriggerNumber;
use components::open_hero_level_trigger_chevron::OpenHeroLevelTriggerChevron;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::OpenHeroLevelTriggerModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn OpenHeroLevelTrigger(props: OpenHeroLevelTriggerModel) -> Element {
    let text = props.text;
    let onclick = props.onclick;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick,
            HeroLevelTriggerLabel {}
            HeroLevelTriggerNumber {
                text,
            }
            OpenHeroLevelTriggerChevron {}
        }
    }
}

assert_component!(OpenHeroLevelTrigger);
