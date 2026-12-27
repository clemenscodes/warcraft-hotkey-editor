use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitDetailPortraitView {
    pub src: Option<String>,
}

impl Layer for UnitDetailPortraitView {
    type Layer = PresentationLayer;
}

impl View for UnitDetailPortraitView {}
