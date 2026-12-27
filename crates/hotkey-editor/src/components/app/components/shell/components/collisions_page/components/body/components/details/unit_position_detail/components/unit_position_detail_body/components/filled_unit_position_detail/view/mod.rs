use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct FilledUnitPositionDetailView {
    pub unit_view: UnitPositionUnitView,
}

impl Layer for FilledUnitPositionDetailView {
    type Layer = PresentationLayer;
}

impl View for FilledUnitPositionDetailView {}
