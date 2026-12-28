pub mod components;
mod model;
mod view;

pub use view::AbilityRowView;
mod style;

use super::super::super::super::super::super::presentation::IslandAbilityData;
use components::conflict_separator::ConflictSeparator;
use components::island_conflict_ability::IslandConflictAbility;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AbilityRowModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AbilityRow(props: AbilityRowView) -> Element {
    let model = AbilityRowModel::from(&props);
    let AbilityRowModel {
        own_ability,
        shared_ability,
    } = model;
    let IslandAbilityData {
        ability_name: own_name,
        ability_identity: own_identity,
        icon_address: own_icon,
        extra_count: own_extra_count,
        inspection: ability_inspection,
    } = own_ability;
    let IslandAbilityData {
        ability_name: shared_name,
        ability_identity: shared_identity,
        icon_address: shared_icon,
        extra_count: shared_extra_count,
        inspection: partner_inspection,
    } = shared_ability;
    rsx! {
        div {
            class: CLASS,
            IslandConflictAbility {
                ability_name: own_name,
                ability_identity: own_identity,
                icon_address: own_icon,
                extra_count: own_extra_count,
                inspection: ability_inspection,
            }
            ConflictSeparator {}
            IslandConflictAbility {
                ability_name: shared_name,
                ability_identity: shared_identity,
                icon_address: shared_icon,
                extra_count: shared_extra_count,
                inspection: partner_inspection,
            }
        }
    }
}

assert_component!(AbilityRow);
