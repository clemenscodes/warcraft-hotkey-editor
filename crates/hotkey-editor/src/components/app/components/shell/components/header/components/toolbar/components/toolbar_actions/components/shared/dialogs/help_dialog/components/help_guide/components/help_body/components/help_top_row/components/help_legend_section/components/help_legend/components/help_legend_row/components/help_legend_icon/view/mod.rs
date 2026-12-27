use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct HelpLegendIconView {
    pub icon: &'static str,
}

impl Layer for HelpLegendIconView {
    type Layer = PresentationLayer;
}

impl View for HelpLegendIconView {}
