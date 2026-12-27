mod model;
mod view;

pub use view::MetadataLineView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::collision_count::CollisionCount;
use crate::components::app::components::shell::components::collisions_page::components::body::components::conflict_object_id::ConflictObjectId;
use crate::components::app::components::shell::components::collisions_page::components::body::components::rival_unit_name::RivalUnitName;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MetadataLineModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MetadataLine(props: MetadataLineModel) -> Element {
    let name = props.name;
    let unit_id = props.unit_id;
    let count = props.count;
    rsx! {
        div {
            class: CLASS,
            RivalUnitName {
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

assert_component!(MetadataLine);
