use super::view::ConflictHotkeyBadgeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::HotkeyToken;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictHotkeyBadgeModel {
    pub letter: HotkeyToken,
}

impl From<&ConflictHotkeyBadgeView> for ConflictHotkeyBadgeModel {
    fn from(view: &ConflictHotkeyBadgeView) -> Self {
        let ConflictHotkeyBadgeView { letter } = view.clone();
        Self { letter }
    }
}

impl Layer for ConflictHotkeyBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictHotkeyBadgeModel {
    type View = ConflictHotkeyBadgeView;
}
