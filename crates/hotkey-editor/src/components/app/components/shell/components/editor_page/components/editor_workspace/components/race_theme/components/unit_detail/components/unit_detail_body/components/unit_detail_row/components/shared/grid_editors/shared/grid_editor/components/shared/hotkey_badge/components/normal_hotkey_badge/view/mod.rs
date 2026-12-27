use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::HotkeyToken;

#[derive(Clone, PartialEq)]
pub struct NormalHotkeyBadgeView {
    pub letter: HotkeyToken,
}

impl Layer for NormalHotkeyBadgeView {
    type Layer = PresentationLayer;
}

impl View for NormalHotkeyBadgeView {}
