pub mod components;
mod model;
mod view;

pub use view::IslandConflictGridView;
mod style;

use components::island_conflict_card::IslandConflictCard;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IslandConflictGridModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IslandConflictGrid(props: IslandConflictGridView) -> Element {
    let model = IslandConflictGridModel::from(&props);
    let conflicts = model.conflicts;
    rsx! {
        div {
            class: CLASS,
            for conflict in conflicts {
                IslandConflictCard {
                    conflict,
                }
            }
        }
    }
}

assert_component!(IslandConflictGrid);
