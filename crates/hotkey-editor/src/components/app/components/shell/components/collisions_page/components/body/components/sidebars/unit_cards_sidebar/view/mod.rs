use crate::components::app::components::shell::components::collisions_page::presentation::CollisionUnitView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitCardsSidebarView<Conflict: Clone + PartialEq + 'static> {
    pub units: Vec<CollisionUnitView<Conflict>>,
}

impl<Conflict: Clone + PartialEq + 'static> Layer for UnitCardsSidebarView<Conflict> {
    type Layer = PresentationLayer;
}

impl<Conflict: Clone + PartialEq + 'static> View for UnitCardsSidebarView<Conflict> {}
