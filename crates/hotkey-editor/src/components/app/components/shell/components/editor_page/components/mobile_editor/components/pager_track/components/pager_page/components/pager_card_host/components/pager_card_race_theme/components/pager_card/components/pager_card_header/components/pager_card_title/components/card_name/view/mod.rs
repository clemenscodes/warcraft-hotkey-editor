use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct CardNameView {
    pub name: String,
}

impl Layer for CardNameView {
    type Layer = PresentationLayer;
}

impl View for CardNameView {}
