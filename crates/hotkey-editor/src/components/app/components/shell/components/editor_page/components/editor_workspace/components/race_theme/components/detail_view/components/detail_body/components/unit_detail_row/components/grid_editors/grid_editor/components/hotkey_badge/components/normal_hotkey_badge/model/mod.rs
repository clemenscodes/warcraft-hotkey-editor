use super::view::NormalHotkeyBadgeView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_core_hotkey::HotkeyToken;

#[derive(Props, Clone, PartialEq)]
pub struct NormalHotkeyBadgeModel {
    pub letter: HotkeyToken,
}

impl From<&NormalHotkeyBadgeView> for NormalHotkeyBadgeModel {
    fn from(view: &NormalHotkeyBadgeView) -> Self {
        let NormalHotkeyBadgeView { letter } = view.clone();
        Self { letter }
    }
}

impl Layer for NormalHotkeyBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for NormalHotkeyBadgeModel {
    type View = NormalHotkeyBadgeView;
}
