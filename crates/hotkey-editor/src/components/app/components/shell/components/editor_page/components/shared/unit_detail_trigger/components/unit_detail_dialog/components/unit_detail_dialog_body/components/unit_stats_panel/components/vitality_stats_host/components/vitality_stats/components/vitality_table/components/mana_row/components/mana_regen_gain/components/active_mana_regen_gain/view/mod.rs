use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ActiveManaRegenGainView {
    pub text: String,
}

impl Layer for ActiveManaRegenGainView {
    type Layer = PresentationLayer;
}

impl View for ActiveManaRegenGainView {}
