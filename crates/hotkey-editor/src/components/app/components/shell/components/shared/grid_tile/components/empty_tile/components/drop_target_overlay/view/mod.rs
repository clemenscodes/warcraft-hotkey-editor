use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct DropTargetOverlayView {
    pub active: bool,
}

impl Layer for DropTargetOverlayView {
    type Layer = PresentationLayer;
}

impl View for DropTargetOverlayView {}
