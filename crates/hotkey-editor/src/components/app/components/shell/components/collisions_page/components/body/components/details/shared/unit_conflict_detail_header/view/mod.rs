use crate::components::app::components::shell::components::collisions_page::presentation::UnitIconView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitConflictDetailHeaderView {
    pub unit: UnitIconView,
    pub count: usize,
}

impl Layer for UnitConflictDetailHeaderView {
    type Layer = PresentationLayer;
}

impl View for UnitConflictDetailHeaderView {}
