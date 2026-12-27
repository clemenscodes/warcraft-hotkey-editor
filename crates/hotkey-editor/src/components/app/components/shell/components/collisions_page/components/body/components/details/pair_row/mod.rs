mod model;
mod view;

pub use view::PairRowView;
mod state;
mod style;

use super::clash_marker::ClashMarker;
use super::conflict_card_model::ConflictAbilityData;
use super::rival_ability::RivalAbility;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PairRowModel;
pub use state::AbilityPair;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PairRow(props: PairRowModel) -> Element {
    let Some(pair) = props.pair else {
        return rsx! {};
    };
    let AbilityPair {
        left,
        right,
        marker,
    } = pair;
    let ConflictAbilityData {
        name: left_name,
        ability_id: left_ability_id,
        icon_url: left_icon_url,
        unit_id: left_unit_id,
    } = left;
    let ConflictAbilityData {
        name: right_name,
        ability_id: right_ability_id,
        icon_url: right_icon_url,
        unit_id: right_unit_id,
    } = right;
    rsx! {
        div {
            class: CLASS,
            RivalAbility {
                ability_name: left_name,
                ability_id: left_ability_id,
                icon_url: left_icon_url,
                unit_id: left_unit_id,
            }
            ClashMarker {
                marker,
                is_top: false,
            }
            RivalAbility {
                ability_name: right_name,
                ability_id: right_ability_id,
                icon_url: right_icon_url,
                unit_id: right_unit_id,
            }
        }
    }
}

assert_component!(PairRow);
