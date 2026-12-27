pub mod components;
mod model;
mod presentation;
mod view;

pub use view::IslandConflictAbilityView;

mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::details::conflict_ability_name::ConflictAbilityName;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::conflict_ability_trigger::ConflictAbilityTrigger;
use crate::components::app::components::shell::components::collisions_page::components::body::components::conflict_object_id::ConflictObjectId;
use crate::components::app::components::shell::components::carriers_dialog::CarriersDialog;
use components::conflict_more::ConflictMore;
use dioxus::prelude::{Callback, Element, ReadableExt, WritableExt, component, dioxus_elements, rsx};
use presentation::{IslandConflictAbilityPresentation, use_island_conflict_ability};
use model::IslandConflictAbilityModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IslandConflictAbility(props: IslandConflictAbilityModel) -> Element {
    let IslandConflictAbilityPresentation {
        mut open_state,
        icon_src,
        icon_alt,
        onclick,
        ability_name,
        ability_id,
        extra_count,
    } = use_island_conflict_ability(&props);
    rsx! {
        div {
            class: CLASS,
            ConflictAbilityTrigger {
                onclick,
                icon_src,
                icon_alt,
            }
            ConflictAbilityName {
                text: ability_name,
            }
            ConflictObjectId {
                object_id: ability_id,
            }
            if extra_count > 0 {
                ConflictMore {
                    count: extra_count,
                    onclick,
                }
            }
        }
        CarriersDialog {
            ability: open_state.read().clone(),
            on_close: Callback::new(move |()| open_state.set(None)),
        }
    }
}

assert_component!(IslandConflictAbility);
