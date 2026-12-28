use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeysContentView {
    pub units: Vec<HotkeyUnitView>,
}

impl Layer for HotkeysContentView {
    type Layer = PresentationLayer;
}

impl View for HotkeysContentView {}
