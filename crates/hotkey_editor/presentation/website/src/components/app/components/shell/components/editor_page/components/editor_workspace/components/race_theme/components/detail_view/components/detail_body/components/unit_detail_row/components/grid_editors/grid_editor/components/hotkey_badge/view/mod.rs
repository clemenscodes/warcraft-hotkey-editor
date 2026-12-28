use super::state::HotkeyBadgeState;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_core_hotkey::HotkeyToken;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyBadgeView {
    pub letter: HotkeyToken,
    #[props(default)]
    pub state: HotkeyBadgeState,
}

impl Layer for HotkeyBadgeView {
    type Layer = PresentationLayer;
}

impl View for HotkeyBadgeView {}
