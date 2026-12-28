pub mod components;
mod model;
mod view;

pub use view::UnitPositionConflictGridView;
mod style;

use components::unit_position_conflict_card::UnitPositionConflictCard;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitPositionConflictGridModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitPositionConflictGrid(props: UnitPositionConflictGridView) -> Element {
    let model = UnitPositionConflictGridModel::from(&props);
    let conflicts = model.conflicts;
    let unit_identity = model.unit_identity;
    rsx! {
        div {
            class: CLASS,
            for conflict in conflicts {
                UnitPositionConflictCard {
                    conflict,
                    unit_identity,
                }
            }
        }
    }
}

assert_component!(UnitPositionConflictGrid);
