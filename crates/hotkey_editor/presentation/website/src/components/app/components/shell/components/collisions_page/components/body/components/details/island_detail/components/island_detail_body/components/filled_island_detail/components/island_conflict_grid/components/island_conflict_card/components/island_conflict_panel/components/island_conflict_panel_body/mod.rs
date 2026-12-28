pub mod components;
mod model;
mod style;
mod view;

pub use view::{IslandConflictCardData, IslandConflictPanelBodyView};

use super::super::super::super::presentation::IslandUnitData;
use components::ability_row::AbilityRow;
use components::island_conflict_unit::IslandConflictUnit;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IslandConflictPanelBodyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IslandConflictPanelBody(props: IslandConflictPanelBodyView) -> Element {
    let model = IslandConflictPanelBodyModel::from(&props);
    let cards = model.cards;
    let content = cards.into_iter().next().map(|card| {
        let IslandConflictCardData {
            unit,
            own_ability,
            shared_ability,
        } = card;
        let IslandUnitData {
            unit_identity,
            icon_address,
            name,
        } = unit;
        rsx! {
                IslandConflictUnit {
                    unit_identity,
                    icon_address,
                    name,
                }
                AbilityRow {
                    own_ability,
                    shared_ability,
                }
        }
    });
    rsx! {
        div {
            class: CLASS,
            {content}
        }
    }
}

assert_component!(IslandConflictPanelBody);
