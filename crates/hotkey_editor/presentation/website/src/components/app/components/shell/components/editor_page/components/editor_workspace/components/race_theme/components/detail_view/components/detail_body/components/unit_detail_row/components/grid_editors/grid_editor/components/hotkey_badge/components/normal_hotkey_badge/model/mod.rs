use super::view::NormalHotkeyBadgeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::hotkey::HotkeyToken;

#[derive(Clone, PartialEq)]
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
