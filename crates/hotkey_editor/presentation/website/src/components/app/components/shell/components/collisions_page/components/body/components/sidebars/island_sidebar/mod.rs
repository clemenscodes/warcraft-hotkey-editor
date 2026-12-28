mod model;
mod presentation;
mod view;

pub use view::IslandSidebarView;

use super::collision_sidebar::CollisionSidebar;
use dioxus::prelude::{Element, component, rsx};
use model::IslandSidebarModel;
use presentation::{IslandSidebarPresentation, use_island_sidebar_presentation};
use tw_macro::assert_component;

#[component]
pub fn IslandSidebar(props: IslandSidebarView) -> Element {
    let model = IslandSidebarModel::from(&props);
    let IslandSidebarPresentation { cards } = use_island_sidebar_presentation(&model);
    rsx! {
        CollisionSidebar {
            cards,
        }
    }
}

assert_component!(IslandSidebar);
