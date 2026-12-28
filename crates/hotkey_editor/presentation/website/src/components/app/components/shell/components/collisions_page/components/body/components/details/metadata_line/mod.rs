mod model;
mod view;

pub use view::MetadataLineView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::collision_count::CollisionCount;
use crate::components::app::components::shell::components::collisions_page::components::body::components::conflict_object_code::ConflictObjectCode;
use crate::components::app::components::shell::components::collisions_page::components::body::components::rival_unit_name::RivalUnitName;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MetadataLineModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MetadataLine(props: MetadataLineView) -> Element {
    let model = MetadataLineModel::from(&props);
    let name = model.name;
    let unit_identity = model.unit_identity;
    let count = model.count;
    rsx! {
        div {
            class: CLASS,
            RivalUnitName {
                text: name,
            }
            ConflictObjectCode {
                object_identity: unit_identity,
            }
            CollisionCount {
                count,
            }
        }
    }
}

assert_component!(MetadataLine);
