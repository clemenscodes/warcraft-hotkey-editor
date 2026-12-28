pub mod components;
mod model;
mod view;

pub use view::OpenHeroLevelTriggerView;
mod style;

use super::hero_level_trigger_label::HeroLevelTriggerLabel;
use super::level_figure::LevelFigure;
use components::open_hero_level_trigger_chevron::OpenHeroLevelTriggerChevron;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::OpenHeroLevelTriggerModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn OpenHeroLevelTrigger(props: OpenHeroLevelTriggerView) -> Element {
    let model = OpenHeroLevelTriggerModel::from(&props);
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
            OpenHeroLevelTriggerChevron {}
        }
    }
}

assert_component!(OpenHeroLevelTrigger);
