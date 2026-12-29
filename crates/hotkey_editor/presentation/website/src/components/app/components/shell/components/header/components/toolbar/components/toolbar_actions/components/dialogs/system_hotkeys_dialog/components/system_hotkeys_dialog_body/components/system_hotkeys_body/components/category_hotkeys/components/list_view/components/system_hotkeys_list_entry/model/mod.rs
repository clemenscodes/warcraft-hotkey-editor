use super::view::SystemHotkeysListEntryView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct SystemHotkeysListEntryModel {
    pub section_identity: ObjectIdentity,
    pub comment: String,
}

impl From<&SystemHotkeysListEntryView> for SystemHotkeysListEntryModel {
    fn from(view: &SystemHotkeysListEntryView) -> Self {
        let SystemHotkeysListEntryView {
            section_identity,
            comment,
        } = view.clone();
        Self {
            section_identity,
            comment,
        }
    }
}

impl Layer for SystemHotkeysListEntryModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysListEntryModel {
    type View = SystemHotkeysListEntryView;
}
