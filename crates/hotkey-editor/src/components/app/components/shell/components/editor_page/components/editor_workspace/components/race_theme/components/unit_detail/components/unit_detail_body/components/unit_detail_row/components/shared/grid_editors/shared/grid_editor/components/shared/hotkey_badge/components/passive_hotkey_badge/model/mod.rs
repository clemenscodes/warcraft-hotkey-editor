use super::view::PassiveHotkeyBadgeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::HotkeyToken;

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
