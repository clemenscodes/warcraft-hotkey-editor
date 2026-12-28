pub mod components;
mod model;
mod presentation;
mod view;

pub use view::MenuPanelView;
mod style;

use components::hero_level_option::HeroLevelOption;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MenuPanelModel;
use presentation::compose_hero_level_options;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MenuPanel(props: MenuPanelView) -> Element {
    let model = MenuPanelModel::from(&props);
    let options = compose_hero_level_options(&model);
    rsx! {
        div {
            class: CLASS,
            for option in options {
                HeroLevelOption {
                    key: "{option.level_index}",
                    level_index: option.level_index,
                    close_handler: option.close_handler,
                }
            }
        }
    }
}

assert_component!(MenuPanel);
