use super::state::HotkeyBadgeState;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::hotkey::HotkeyToken;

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
