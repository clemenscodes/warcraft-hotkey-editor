mod model;
mod view;

pub use view::CollisionCardPrimaryView;

use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::state::CollisionCardContent;
use crate::components::app::components::shell::components::collisions_page::components::body::components::conflict_object_id::ConflictObjectId;
use crate::components::app::components::shell::components::collisions_page::components::body::components::coordinate::Coordinate;
use crate::components::app::components::shell::components::collisions_page::components::body::components::conflict_unit_name::ConflictUnitName;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::CollisionCardPrimaryModel;

#[component]
pub fn CollisionCardPrimary(props: CollisionCardPrimaryModel) -> Element {
    match props.content {
        CollisionCardContent::Unit { name, unit_id, .. } => rsx! {
            ConflictUnitName {
                text: name,
            }
            ConflictObjectId {
                object_id: unit_id,
            }
        },
        CollisionCardContent::Island { coordinate } => rsx! {
            Coordinate {
                coordinate,
            }
        },
    }
}

assert_component!(CollisionCardPrimary);
