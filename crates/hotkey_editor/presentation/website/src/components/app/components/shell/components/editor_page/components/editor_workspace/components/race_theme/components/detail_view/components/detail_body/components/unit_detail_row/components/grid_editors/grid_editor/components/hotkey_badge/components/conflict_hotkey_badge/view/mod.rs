use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::hotkey::HotkeyToken;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictHotkeyBadgeView {
    pub letter: HotkeyToken,
}

impl Layer for ConflictHotkeyBadgeView {
    type Layer = PresentationLayer;
}

impl View for ConflictHotkeyBadgeView {}
