use crate::components::app::components::shell::components::collisions_page::presentation::CollisionUnitView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct UnitCardsSidebarView<Conflict: Clone + PartialEq + 'static> {
    pub units: Vec<CollisionUnitView<Conflict>>,
}

impl<Conflict: Clone + PartialEq + 'static> Layer for UnitCardsSidebarView<Conflict> {
    type Layer = PresentationLayer;
}

impl<Conflict: Clone + PartialEq + 'static> View for UnitCardsSidebarView<Conflict> {}
