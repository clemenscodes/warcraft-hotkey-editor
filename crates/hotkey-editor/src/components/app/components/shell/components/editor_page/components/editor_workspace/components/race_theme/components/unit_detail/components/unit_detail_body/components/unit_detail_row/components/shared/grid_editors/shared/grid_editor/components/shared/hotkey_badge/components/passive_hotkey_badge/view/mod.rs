use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::HotkeyToken;

#[derive(Clone, PartialEq)]
pub struct PassiveHotkeyBadgeView {
    pub letter: HotkeyToken,
}

impl Layer for PassiveHotkeyBadgeView {
    type Layer = PresentationLayer;
}

impl View for PassiveHotkeyBadgeView {}
