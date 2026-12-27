use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct HelpInlineIconView {
    pub icon: &'static str,
}

impl Layer for HelpInlineIconView {
    type Layer = PresentationLayer;
}

impl View for HelpInlineIconView {}
