mod model;
mod view;

pub use view::MultipleStackView;
mod style;

use super::clash_marker::ClashMarker;
use super::conflict_card_model::ConflictAbilityData;
use super::rival_ability::RivalAbility;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MultipleStackModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MultipleStack(props: MultipleStackModel) -> Element {
    let abilities = props.abilities;
    if abilities.is_empty() {
        return rsx! {};
    }
    let marker = props.marker;
    rsx! {
        ClashMarker {
            marker,
            is_top: true,
        }
        div {
            class: CLASS,
            for ConflictAbilityData { name, ability_id, icon_url, unit_id } in abilities {
                RivalAbility {
                    ability_name: name,
                    ability_id,
                    icon_url,
                    unit_id,
                }
            }
        }
    }
}

assert_component!(MultipleStack);
