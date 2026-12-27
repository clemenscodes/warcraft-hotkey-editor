mod model;
mod view;

mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::collision_count::CollisionCount;
use crate::components::app::components::shell::components::collisions_page::components::body::components::coordinate::Coordinate;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IslandConflictMetaModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IslandConflictMeta(props: IslandConflictMetaModel) -> Element {
    let coordinate = props.coordinate;
    let count = props.count;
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

assert_component!(IslandConflictMeta);
