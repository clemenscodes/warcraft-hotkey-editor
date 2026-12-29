use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyUnitRowIconHostView {
    pub icon_address: Option<String>,
    #[props(into)]
    pub alternative: String,
}

impl Layer for HotkeyUnitRowIconHostView {
    type Layer = PresentationLayer;
}

impl View for HotkeyUnitRowIconHostView {}
