use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyPagerCardView {
    pub unit: HotkeyUnitView,
}

impl Layer for HotkeyPagerCardView {
    type Layer = PresentationLayer;
}

impl View for HotkeyPagerCardView {}
