use super::state::HotkeyBadgeState;
use super::view::HotkeyBadgeView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_core_hotkey::HotkeyToken;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyBadgeModel {
    pub letter: HotkeyToken,
    #[props(default)]
    pub state: HotkeyBadgeState,
}

impl From<&HotkeyBadgeView> for HotkeyBadgeModel {
    fn from(view: &HotkeyBadgeView) -> Self {
        let HotkeyBadgeView { letter, state } = view.clone();
        Self { letter, state }
    }
}

impl Layer for HotkeyBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyBadgeModel {
    type View = HotkeyBadgeView;
}
