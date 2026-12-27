use super::view::SlotButtonView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct SlotButtonModel {
    pub slot_label: String,
    pub section_id: ObjectIdentity,
}

impl From<&SlotButtonView> for SlotButtonModel {
    fn from(view: &SlotButtonView) -> Self {
        let SlotButtonView {
            slot_label,
            section_id,
        } = view.clone();
        Self {
            slot_label,
            section_id,
        }
    }
}

impl Layer for SlotButtonModel {
    type Layer = PresentationLayer;
}

impl Model for SlotButtonModel {
    type View = SlotButtonView;
}
