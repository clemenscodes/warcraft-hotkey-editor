use super::view::SystemHotkeysListEntryView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct SystemHotkeysListEntryModel {
    pub section_id: ObjectIdentity,
    pub comment: String,
}

impl From<&SystemHotkeysListEntryView> for SystemHotkeysListEntryModel {
    fn from(view: &SystemHotkeysListEntryView) -> Self {
        let SystemHotkeysListEntryView {
            section_id,
            comment,
        } = view.clone();
        Self {
            section_id,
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
