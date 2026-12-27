use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct DragOverRingView {
    pub active: bool,
}

impl Layer for DragOverRingView {
    type Layer = PresentationLayer;
}

impl View for DragOverRingView {}
