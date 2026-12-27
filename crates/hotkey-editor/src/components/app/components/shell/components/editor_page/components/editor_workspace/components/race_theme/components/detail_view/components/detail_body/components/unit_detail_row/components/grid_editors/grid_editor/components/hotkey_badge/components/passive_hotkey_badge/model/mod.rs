use super::view::PassiveHotkeyBadgeView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_core_hotkey::HotkeyToken;

#[derive(Props, Clone, PartialEq)]
pub struct PassiveHotkeyBadgeModel {
    pub letter: HotkeyToken,
}

impl From<&PassiveHotkeyBadgeView> for PassiveHotkeyBadgeModel {
    fn from(view: &PassiveHotkeyBadgeView) -> Self {
        let PassiveHotkeyBadgeView { letter } = view.clone();
        Self { letter }
    }
}

impl Layer for PassiveHotkeyBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for PassiveHotkeyBadgeModel {
    type View = PassiveHotkeyBadgeView;
}
