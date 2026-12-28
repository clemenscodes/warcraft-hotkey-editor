mod model;
mod presentation;
mod view;
pub use view::UnitCardsSidebarView;

use super::collision_sidebar::CollisionSidebar;
use dioxus::prelude::{Element, component, rsx};
use model::UnitCardsSidebarModel;
use presentation::{
    SelectedCollisionUnit, UnitCardsSidebarPresentation, use_unit_cards_sidebar_presentation,
};
use tw_macro::assert_component;

#[component]
pub fn UnitCardsSidebar<Conflict: Clone + PartialEq + SelectedCollisionUnit + 'static>(
    props: UnitCardsSidebarView<Conflict>,
) -> Element {
    let model = UnitCardsSidebarModel::from(&props);
    let UnitCardsSidebarPresentation { cards, .. } = use_unit_cards_sidebar_presentation(&model);
    rsx! {
        CollisionSidebar {
            cards,
        }
    }
}

assert_component!(UnitCardsSidebar);
