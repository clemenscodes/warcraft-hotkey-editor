mod model;
mod view;

pub use view::ConflictMetaView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::collision_count::CollisionCount;
use crate::components::app::components::shell::components::collisions_page::components::body::components::conflict_object_id::ConflictObjectId;
use crate::components::app::components::shell::components::collisions_page::components::body::components::conflict_unit_name::ConflictUnitName;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictMetaModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictMeta(props: ConflictMetaModel) -> Element {
    let name = props.name;
    let unit_id = props.unit_id;
    let count = props.count;
    rsx! {
        div {
            class: CLASS,
            ConflictUnitName {
                text: name,
            }
            ConflictObjectId {
                object_id: unit_id,
            }
            CollisionCount {
                count,
            }
        }
    }
}

assert_component!(ConflictMeta);
