mod model;
mod view;

mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::collision_count::CollisionCount;
use crate::components::app::components::shell::components::collisions_page::components::body::components::coordinate::Coordinate;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IslandConflictMetadataModel;
use view::IslandConflictMetadataView;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IslandConflictMetadata(props: IslandConflictMetadataView) -> Element {
    let model = IslandConflictMetadataModel::from(&props);
    let coordinate = model.coordinate;
    let count = model.count;
    rsx! {
        div {
            class: CLASS,
            Coordinate {
                coordinate,
            }
            CollisionCount {
                count,
            }
        }
    }
}

assert_component!(IslandConflictMetadata);
