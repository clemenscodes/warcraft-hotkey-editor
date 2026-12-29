use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyUnitDetailView {
    pub units: Vec<HotkeyUnitView>,
}

impl Layer for HotkeyUnitDetailView {
    type Layer = PresentationLayer;
}

impl View for HotkeyUnitDetailView {}
