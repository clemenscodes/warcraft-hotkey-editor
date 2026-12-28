mod model;
mod view;

pub use view::CollisionsBreadcrumbsView;

use crate::components::app::components::shell::components::collisions_page::components::mobile_collisions::components::collision_kind_navigation::CollisionKindNavigation;
use dioxus::prelude::{Element, component, rsx};
use model::CollisionsBreadcrumbsModel;
use tw_macro::assert_component;

#[component]
pub fn CollisionsBreadcrumbs(props: CollisionsBreadcrumbsView) -> Element {
    let model = CollisionsBreadcrumbsModel::from(&props);
    let breadcrumbs = model.breadcrumbs;
    rsx! {
        CollisionKindNavigation {
            breadcrumbs,
        }
    }
}

assert_component!(CollisionsBreadcrumbs);
