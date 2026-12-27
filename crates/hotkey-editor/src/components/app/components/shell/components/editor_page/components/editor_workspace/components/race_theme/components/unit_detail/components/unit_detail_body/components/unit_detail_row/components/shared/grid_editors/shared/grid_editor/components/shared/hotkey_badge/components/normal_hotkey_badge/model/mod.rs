use super::view::NormalHotkeyBadgeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::HotkeyToken;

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
