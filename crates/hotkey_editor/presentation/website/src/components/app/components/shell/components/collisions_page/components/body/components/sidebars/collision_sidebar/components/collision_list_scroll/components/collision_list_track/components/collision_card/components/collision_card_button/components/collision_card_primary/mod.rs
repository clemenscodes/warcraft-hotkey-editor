mod model;
mod view;

pub use view::CollisionCardPrimaryView;

use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::state::CollisionCardContent;
use crate::components::app::components::shell::components::collisions_page::components::body::components::conflict_object_code::ConflictObjectCode;
use crate::components::app::components::shell::components::collisions_page::components::body::components::coordinate::Coordinate;
use crate::components::app::components::shell::components::collisions_page::components::body::components::rival_unit_name::RivalUnitName;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::CollisionCardPrimaryModel;

#[component]
pub fn CollisionCardPrimary(props: CollisionCardPrimaryView) -> Element {
    let model = CollisionCardPrimaryModel::from(&props);
    match model.content {
        CollisionCardContent::Unit {
            name,
            unit_identity,
            ..
        } => rsx! {
            RivalUnitName {
                text: name,
            }
            ConflictObjectCode {
                object_identity: unit_identity,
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
