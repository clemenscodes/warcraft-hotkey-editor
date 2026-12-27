use super::view::SlotObjectIdView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct SlotObjectIdModel {
    pub object_id: ObjectIdentity,
}

impl From<&SlotObjectIdView> for SlotObjectIdModel {
    fn from(view: &SlotObjectIdView) -> Self {
        let SlotObjectIdView { object_id } = view.clone();
        Self { object_id }
    }
}

impl Layer for SlotObjectIdModel {
    type Layer = PresentationLayer;
}

impl Model for SlotObjectIdModel {
    type View = SlotObjectIdView;
}
