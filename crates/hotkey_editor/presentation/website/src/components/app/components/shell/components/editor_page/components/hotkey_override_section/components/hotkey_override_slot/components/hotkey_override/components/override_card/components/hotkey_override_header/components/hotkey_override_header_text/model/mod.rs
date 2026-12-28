use super::view::HotkeyOverrideHeaderTextView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct HotkeyOverrideHeaderTextModel {
    pub name_text: String,
    pub object_identity: ObjectIdentity,
}

impl From<&HotkeyOverrideHeaderTextView> for HotkeyOverrideHeaderTextModel {
    fn from(view: &HotkeyOverrideHeaderTextView) -> Self {
        let HotkeyOverrideHeaderTextView {
            name_text,
            object_identity,
        } = view.clone();
        Self {
            name_text,
            object_identity,
        }
    }
}

impl Layer for HotkeyOverrideHeaderTextModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyOverrideHeaderTextModel {
    type View = HotkeyOverrideHeaderTextView;
}
