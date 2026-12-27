use super::view::UnitCardsSidebarView;
use crate::components::app::components::shell::components::collisions_page::presentation::CollisionUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitCardsSidebarModel<Conflict: Clone + PartialEq + 'static> {
    pub units: Vec<CollisionUnitView<Conflict>>,
}

impl<Conflict: Clone + PartialEq + 'static> From<&UnitCardsSidebarView<Conflict>>
    for UnitCardsSidebarModel<Conflict>
{
    fn from(view: &UnitCardsSidebarView<Conflict>) -> Self {
        let UnitCardsSidebarView { units } = view.clone();
        Self { units }
    }
}

impl<Conflict: Clone + PartialEq + 'static> Layer for UnitCardsSidebarModel<Conflict> {
    type Layer = PresentationLayer;
}

impl<Conflict: Clone + PartialEq + 'static> Model for UnitCardsSidebarModel<Conflict> {
    type View = UnitCardsSidebarView<Conflict>;
}
