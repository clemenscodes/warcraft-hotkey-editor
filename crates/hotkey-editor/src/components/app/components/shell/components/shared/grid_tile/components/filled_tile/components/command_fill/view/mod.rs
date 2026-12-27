use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct CommandFillView {
    pub active: bool,
}

impl Layer for CommandFillView {
    type Layer = PresentationLayer;
}

impl View for CommandFillView {}
