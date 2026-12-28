pub mod components;
mod model;
mod presentation;
mod view;

pub use view::IslandConflictAbilityView;

mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::details::ability_caption::AbilityCaption;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::conflict_ability_trigger::ConflictAbilityTrigger;
use crate::components::app::components::shell::components::collisions_page::components::body::components::conflict_object_code::ConflictObjectCode;
use crate::components::app::components::shell::components::carriers_dialog::CarriersDialog;
use components::conflict_more::ConflictMore;
use dioxus::prelude::{Callback, Element, ReadableExt, WritableExt, component, dioxus_elements, rsx};
use presentation::{IslandConflictAbilityPresentation, use_island_conflict_ability};
use model::IslandConflictAbilityModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IslandConflictAbility(props: IslandConflictAbilityView) -> Element {
    let model = IslandConflictAbilityModel::from(&props);
    let IslandConflictAbilityPresentation {
        mut open_state,
        icon_source,
        icon_alternative,
        click_handler,
        ability_name,
        ability_identity,
        extra_count,
    } = use_island_conflict_ability(&model);
    rsx! {
        div {
            class: CLASS,
            ConflictAbilityTrigger {
                click_handler,
                icon_source,
                icon_alternative,
            }
            AbilityCaption {
                text: ability_name,
            }
            ConflictObjectCode {
                object_identity: ability_identity,
            }
            if extra_count > 0 {
                ConflictMore {
                    count: extra_count,
                    click_handler,
                }
            }
        }
        CarriersDialog {
            ability: open_state.read().clone(),
            close_handler: Callback::new(move |()| open_state.set(None)),
        }
    }
}

assert_component!(IslandConflictAbility);
