use super::state::HotkeyBadgeState;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_core_hotkey::HotkeyToken;

#[derive(Clone, PartialEq)]
pub struct HotkeyBadgeView {
    pub letter: HotkeyToken,
    pub state: HotkeyBadgeState,
}

impl Layer for HotkeyBadgeView {
    type Layer = PresentationLayer;
}

impl View for HotkeyBadgeView {}
