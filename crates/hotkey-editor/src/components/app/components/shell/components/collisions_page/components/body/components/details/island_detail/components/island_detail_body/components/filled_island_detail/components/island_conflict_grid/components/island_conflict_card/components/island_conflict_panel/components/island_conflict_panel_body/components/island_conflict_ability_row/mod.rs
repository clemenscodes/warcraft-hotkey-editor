pub mod components;
mod model;
mod view;

pub use view::IslandConflictAbilityRowView;
mod style;

use super::super::super::super::super::super::presentation::IslandAbilityData;
use components::conflict_separator::ConflictSeparator;
use components::island_conflict_ability::IslandConflictAbility;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IslandConflictAbilityRowModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IslandConflictAbilityRow(props: IslandConflictAbilityRowModel) -> Element {
    let IslandConflictAbilityRowModel {
        own_ability,
        shared_ability,
    } = props;
    let IslandAbilityData {
        ability_name: own_name,
        ability_id: own_id,
        icon_url: own_icon,
        extra_count: own_extra,
        inspection: ability_inspection,
    } = own_ability;
    let IslandAbilityData {
        ability_name: shared_name,
        ability_id: shared_id,
        icon_url: shared_icon,
        extra_count: shared_extra,
        inspection: partner_inspection,
    } = shared_ability;
    rsx! {
        div {
            class: CLASS,
            IslandConflictAbility {
                ability_name: own_name,
                ability_id: own_id,
                icon_url: own_icon,
                extra_count: own_extra,
                inspection: ability_inspection,
            }
            ConflictSeparator {}
            IslandConflictAbility {
                ability_name: shared_name,
                ability_id: shared_id,
                icon_url: shared_icon,
                extra_count: shared_extra,
                inspection: partner_inspection,
            }
        }
    }
}

assert_component!(IslandConflictAbilityRow);
