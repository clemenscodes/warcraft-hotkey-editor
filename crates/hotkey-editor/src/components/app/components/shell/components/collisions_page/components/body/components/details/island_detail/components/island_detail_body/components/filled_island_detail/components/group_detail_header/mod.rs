mod components;
mod model;
mod view;

pub use view::GroupDetailHeaderView;
mod style;

use components::island_conflict_meta::IslandConflictMeta;
use components::mini_grid_slot::MiniGridSlot;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::GroupDetailHeaderModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn GroupDetailHeader(props: GroupDetailHeaderModel) -> Element {
    let coordinate = props.coordinate;
    let count = props.count;
    rsx! {
        header {
            class: CLASS,
            MiniGridSlot {
                coordinate,
            }
            IslandConflictMeta {
                coordinate,
                count,
            }
        }
    }
}

assert_component!(GroupDetailHeader);
