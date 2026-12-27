use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ChevronIconView {
    pub is_open: bool,
}

impl Layer for ChevronIconView {
    type Layer = PresentationLayer;
}

impl View for ChevronIconView {}
