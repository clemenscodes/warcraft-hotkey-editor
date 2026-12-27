mod model;
mod presentation;
mod view;

pub use view::RivalAbilityView;
mod style;

use super::ability_caption::AbilityCaption;
use super::conflict_ability_trigger::ConflictAbilityTrigger;
use crate::components::app::components::shell::components::collisions_page::components::body::components::conflict_object_id::ConflictObjectId;
use presentation::{RivalAbilityPresentation, use_rival_ability};
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RivalAbilityModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RivalAbility(props: RivalAbilityModel) -> Element {
    let RivalAbilityPresentation {
        onclick,
        icon_src,
        icon_alt,
        name,
        ability_id,
    } = use_rival_ability(&props);
    rsx! {
        div {
            class: CLASS,
            ConflictAbilityTrigger {
                onclick,
                icon_src,
                icon_alt,
            }
            AbilityCaption {
                text: name,
            }
            ConflictObjectId {
                object_id: ability_id,
            }
        }
    }
}

assert_component!(RivalAbility);
