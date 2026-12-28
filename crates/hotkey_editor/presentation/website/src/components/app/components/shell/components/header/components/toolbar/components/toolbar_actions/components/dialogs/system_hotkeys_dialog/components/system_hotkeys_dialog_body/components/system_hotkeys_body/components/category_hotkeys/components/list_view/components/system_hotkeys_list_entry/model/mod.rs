use super::view::SystemHotkeysListEntryView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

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
