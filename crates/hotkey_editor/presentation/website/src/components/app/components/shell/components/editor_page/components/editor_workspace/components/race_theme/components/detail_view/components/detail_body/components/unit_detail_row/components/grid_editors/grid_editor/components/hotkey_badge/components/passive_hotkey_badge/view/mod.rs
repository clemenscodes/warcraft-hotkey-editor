use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_core_hotkey::HotkeyToken;

#[derive(Props, Clone, PartialEq)]
pub struct PassiveHotkeyBadgeView {
    pub letter: HotkeyToken,
}

impl Layer for PassiveHotkeyBadgeView {
    type Layer = PresentationLayer;
}

impl View for PassiveHotkeyBadgeView {}
