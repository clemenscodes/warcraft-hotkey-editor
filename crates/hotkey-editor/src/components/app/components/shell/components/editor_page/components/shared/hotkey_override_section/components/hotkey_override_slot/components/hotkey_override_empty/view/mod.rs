use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct HotkeyOverrideEmptyView {
    pub message: String,
}

impl Layer for HotkeyOverrideEmptyView {
    type Layer = PresentationLayer;
}

impl View for HotkeyOverrideEmptyView {}
