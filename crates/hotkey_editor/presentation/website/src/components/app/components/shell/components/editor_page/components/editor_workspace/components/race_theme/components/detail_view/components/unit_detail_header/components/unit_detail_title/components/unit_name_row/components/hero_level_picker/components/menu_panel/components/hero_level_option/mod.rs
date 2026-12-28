pub mod components;
mod model;
mod presentation;
mod view;

pub use view::HeroLevelOptionView;

use components::active_hero_level_option::ActiveHeroLevelOption;
use components::idle_hero_level_option::IdleHeroLevelOption;
use dioxus::prelude::{Element, component, rsx};
use model::HeroLevelOptionModel;
use presentation::{HeroLevelOptionPresentation, use_hero_level_option};
use tw_macro::assert_component;

#[component]
pub fn HeroLevelOption(props: HeroLevelOptionView) -> Element {
    let model = HeroLevelOptionModel::from(&props);
    let HeroLevelOptionPresentation {
        activity,
        label,
        click_handler,
    } = use_hero_level_option(&model);
    match activity {
        true => rsx! {
            ActiveHeroLevelOption {
                label,
                click_handler,
            }
        },
        false => rsx! {
            IdleHeroLevelOption {
                label,
                click_handler,
            }
        },
    }
}

assert_component!(HeroLevelOption);
