mod model;
mod presentation;
mod view;

pub use view::RivalAbilityView;
mod style;

use super::ability_caption::AbilityCaption;
use super::conflict_ability_trigger::ConflictAbilityTrigger;
use crate::components::app::components::shell::components::collisions_page::components::body::components::conflict_object_code::ConflictObjectCode;
use presentation::{RivalAbilityPresentation, use_rival_ability};
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RivalAbilityModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RivalAbility(props: RivalAbilityView) -> Element {
    let model = RivalAbilityModel::from(&props);
    let RivalAbilityPresentation {
        click_handler,
        icon_source,
        icon_alternative,
        name,
        ability_identity,
    } = use_rival_ability(&model);
    rsx! {
        div {
            class: CLASS,
            ConflictAbilityTrigger {
                click_handler,
                icon_source,
                icon_alternative,
            }
            AbilityCaption {
                text: name,
            }
            ConflictObjectCode {
                object_identity: ability_identity,
            }
        }
    }
}

assert_component!(RivalAbility);
