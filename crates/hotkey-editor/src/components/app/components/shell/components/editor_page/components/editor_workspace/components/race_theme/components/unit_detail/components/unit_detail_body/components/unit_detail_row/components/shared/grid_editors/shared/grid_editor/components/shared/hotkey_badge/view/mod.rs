use super::state::HotkeyBadgeState;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::HotkeyToken;

#[derive(Clone, PartialEq)]
pub struct HotkeyBadgeView {
    pub letter: HotkeyToken,
    pub state: HotkeyBadgeState,
}

impl Layer for HotkeyBadgeView {
    type Layer = PresentationLayer;
}

impl View for HotkeyBadgeView {}
