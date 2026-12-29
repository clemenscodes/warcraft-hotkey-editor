use super::view::ConflictHotkeyBadgeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::hotkey::HotkeyToken;

#[derive(Clone, PartialEq)]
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
