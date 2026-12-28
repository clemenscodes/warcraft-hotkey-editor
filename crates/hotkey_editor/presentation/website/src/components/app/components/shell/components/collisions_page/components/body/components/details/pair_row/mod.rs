mod model;
mod view;

pub use view::PairRowView;
mod state;
mod style;

use super::clash_marker::ClashMarker;
use super::outline::ConflictAbilityData;
use super::rival_ability::RivalAbility;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PairRowModel;
pub use state::AbilityPair;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PairRow(props: PairRowView) -> Element {
    let model = PairRowModel::from(&props);
    let Some(pair) = model.pair else {
        return rsx! {};
    };
    let AbilityPair {
        left_side,
        right,
        marker,
    } = pair;
    let ConflictAbilityData {
        name: left_name,
        ability_identity: left_ability_identity,
        icon_address: left_icon_address,
        unit_identity: left_unit_identity,
    } = left_side;
    let ConflictAbilityData {
        name: right_name,
        ability_identity: right_ability_identity,
        icon_address: right_icon_address,
        unit_identity: right_unit_identity,
    } = right;
    rsx! {
        div {
            class: CLASS,
            RivalAbility {
                ability_name: left_name,
                ability_identity: left_ability_identity,
                icon_address: left_icon_address,
                unit_identity: left_unit_identity,
            }
            ClashMarker {
                marker,
                top_row_state: false,
            }
            RivalAbility {
                ability_name: right_name,
                ability_identity: right_ability_identity,
                icon_address: right_icon_address,
                unit_identity: right_unit_identity,
            }
        }
    }
}

assert_component!(PairRow);
