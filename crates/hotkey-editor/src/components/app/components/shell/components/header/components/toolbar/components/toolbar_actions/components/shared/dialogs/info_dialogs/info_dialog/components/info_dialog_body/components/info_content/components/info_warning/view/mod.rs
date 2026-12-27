use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct InfoWarningView {
    pub warning: Option<&'static str>,
}

impl Layer for InfoWarningView {
    type Layer = PresentationLayer;
}

impl View for InfoWarningView {}
