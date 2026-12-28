pub mod components;
mod model;
mod view;

pub use view::MobileCollisionsView;
mod style;

use components::collision_kind_navigation::CollisionKindNavigation;
use components::conflict_pager::ConflictPager;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MobileCollisionsModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MobileCollisions(props: MobileCollisionsView) -> Element {
    let model = MobileCollisionsModel::from(&props);
    let breadcrumbs = model.breadcrumbs;
    let content = model.content;
    rsx! {
        div {
            class: CLASS,
            CollisionKindNavigation {
                breadcrumbs,
            }
            ConflictPager {
                content,
            }
        }
    }
}

assert_component!(MobileCollisions);
