use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct HotkeyUnitRowIconView {
    pub icon_url: Option<String>,
    pub alt: String,
}

impl Layer for HotkeyUnitRowIconView {
    type Layer = PresentationLayer;
}

impl View for HotkeyUnitRowIconView {}
