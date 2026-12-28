use super::view::SlotButtonView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct SlotButtonModel {
    pub slot_label: String,
    pub section_identity: ObjectIdentity,
}

impl From<&SlotButtonView> for SlotButtonModel {
    fn from(view: &SlotButtonView) -> Self {
        let SlotButtonView {
            slot_label,
            section_identity,
        } = view.clone();
        Self {
            slot_label,
            section_identity,
        }
    }
}

impl Layer for SlotButtonModel {
    type Layer = PresentationLayer;
}

impl Model for SlotButtonModel {
    type View = SlotButtonView;
}
