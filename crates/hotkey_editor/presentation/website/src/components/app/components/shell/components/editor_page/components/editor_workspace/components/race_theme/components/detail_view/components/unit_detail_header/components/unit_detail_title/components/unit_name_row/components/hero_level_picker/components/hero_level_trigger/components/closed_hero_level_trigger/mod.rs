pub mod components;
mod model;
mod view;

pub use view::ClosedHeroLevelTriggerView;
mod style;

use super::hero_level_trigger_label::HeroLevelTriggerLabel;
use super::level_figure::LevelFigure;
use components::closed_hero_level_trigger_chevron::ClosedHeroLevelTriggerChevron;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ClosedHeroLevelTriggerModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ClosedHeroLevelTrigger(props: ClosedHeroLevelTriggerView) -> Element {
    let model = ClosedHeroLevelTriggerModel::from(&props);
    let text = model.text;
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick: click_handler,
            HeroLevelTriggerLabel {}
            LevelFigure {
                text,
            }
            ClosedHeroLevelTriggerChevron {}
        }
    }
}

assert_component!(ClosedHeroLevelTrigger);
