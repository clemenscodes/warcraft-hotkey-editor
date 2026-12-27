pub mod components;
mod model;
mod view;

pub use view::ClosedHeroLevelTriggerView;
mod style;

use super::hero_level_trigger_label::HeroLevelTriggerLabel;
use super::hero_level_trigger_number::HeroLevelTriggerNumber;
use components::closed_hero_level_trigger_chevron::ClosedHeroLevelTriggerChevron;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ClosedHeroLevelTriggerModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ClosedHeroLevelTrigger(props: ClosedHeroLevelTriggerModel) -> Element {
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
            ClosedHeroLevelTriggerChevron {}
        }
    }
}

assert_component!(ClosedHeroLevelTrigger);
