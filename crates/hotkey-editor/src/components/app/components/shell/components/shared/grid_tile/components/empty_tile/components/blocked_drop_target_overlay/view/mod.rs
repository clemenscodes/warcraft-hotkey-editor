use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct BlockedDropTargetOverlayView {
    pub active: bool,
}

impl Layer for BlockedDropTargetOverlayView {
    type Layer = PresentationLayer;
}

impl View for BlockedDropTargetOverlayView {}
