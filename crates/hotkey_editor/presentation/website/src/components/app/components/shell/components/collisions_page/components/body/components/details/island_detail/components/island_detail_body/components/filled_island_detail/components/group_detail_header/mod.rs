mod components;
mod model;
mod view;

pub use view::GroupDetailHeaderView;
mod style;

use components::island_conflict_metadata::IslandConflictMetadata;
use components::mini_grid_slot::MiniGridSlot;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::GroupDetailHeaderModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn GroupDetailHeader(props: GroupDetailHeaderView) -> Element {
    let model = GroupDetailHeaderModel::from(&props);
    let coordinate = model.coordinate;
    let count = model.count;
    rsx! {
        header {
            class: CLASS,
            MiniGridSlot {
                coordinate,
            }
            IslandConflictMetadata {
                coordinate,
                count,
            }
        }
    }
}

assert_component!(GroupDetailHeader);
