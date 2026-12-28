mod model;
mod view;

pub use view::MultipleStackView;
mod style;

use super::clash_marker::ClashMarker;
use super::outline::ConflictAbilityData;
use super::rival_ability::RivalAbility;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MultipleStackModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MultipleStack(props: MultipleStackView) -> Element {
    let model = MultipleStackModel::from(&props);
    let abilities = model.abilities;
    if abilities.is_empty() {
        return rsx! {};
    }
    let marker = model.marker;
    rsx! {
        ClashMarker {
            marker,
            top_row_state: true,
        }
        div {
            class: CLASS,
            for ConflictAbilityData { name, ability_identity, icon_address, unit_identity } in abilities {
                RivalAbility {
                    ability_name: name,
                    ability_identity,
                    icon_address,
                    unit_identity,
                }
            }
        }
    }
}

assert_component!(MultipleStack);
