use super::state::HotkeyBadgeState;
use super::view::HotkeyBadgeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::hotkey::HotkeyToken;

#[derive(Clone, PartialEq)]
pub struct HotkeyBadgeModel {
    pub letter: HotkeyToken,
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
