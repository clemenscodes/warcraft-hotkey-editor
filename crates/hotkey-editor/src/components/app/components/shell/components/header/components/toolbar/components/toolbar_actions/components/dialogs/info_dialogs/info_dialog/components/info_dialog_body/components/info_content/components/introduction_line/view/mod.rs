use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct IntroductionLineView {
    pub intro: &'static str,
}

impl Layer for IntroductionLineView {
    type Layer = PresentationLayer;
}

impl View for IntroductionLineView {}
