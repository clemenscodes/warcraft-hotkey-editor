use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct FilledHotkeyUnitDetailView {
    pub unit_view: HotkeyUnitView,
}

impl Layer for FilledHotkeyUnitDetailView {
    type Layer = PresentationLayer;
}

impl View for FilledHotkeyUnitDetailView {}
