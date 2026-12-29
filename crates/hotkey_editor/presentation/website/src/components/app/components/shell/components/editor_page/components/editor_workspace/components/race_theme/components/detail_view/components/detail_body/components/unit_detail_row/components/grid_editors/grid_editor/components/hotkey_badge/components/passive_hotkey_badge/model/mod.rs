use super::view::PassiveHotkeyBadgeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::hotkey::HotkeyToken;

#[derive(Clone, PartialEq)]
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
