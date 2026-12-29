use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyUnitRowIconView {
    pub icon_address: Option<String>,
    #[props(into)]
    pub alternative: String,
}

impl Layer for HotkeyUnitRowIconView {
    type Layer = PresentationLayer;
}

impl View for HotkeyUnitRowIconView {}
