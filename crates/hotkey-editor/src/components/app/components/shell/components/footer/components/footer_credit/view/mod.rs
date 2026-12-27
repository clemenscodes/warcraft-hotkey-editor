use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct FooterCreditView {
    pub lead: &'static str,
    pub tail: &'static str,
    pub heart: &'static str,
}

impl Layer for FooterCreditView {
    type Layer = PresentationLayer;
}

impl View for FooterCreditView {}
