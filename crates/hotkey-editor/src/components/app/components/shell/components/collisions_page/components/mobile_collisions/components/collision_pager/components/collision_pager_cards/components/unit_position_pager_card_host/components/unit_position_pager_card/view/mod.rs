use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitPositionPagerCardView {
    pub unit: UnitPositionUnitView,
}

impl Layer for UnitPositionPagerCardView {
    type Layer = PresentationLayer;
}

impl View for UnitPositionPagerCardView {}
