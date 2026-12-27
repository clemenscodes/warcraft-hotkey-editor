use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ActiveAccentView {
    pub hidden: bool,
}

impl Layer for ActiveAccentView {
    type Layer = PresentationLayer;
}

impl View for ActiveAccentView {}
