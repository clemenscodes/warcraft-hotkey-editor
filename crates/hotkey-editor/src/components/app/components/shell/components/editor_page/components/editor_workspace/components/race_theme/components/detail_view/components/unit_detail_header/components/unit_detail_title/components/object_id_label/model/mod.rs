use super::view::ObjectIdLabelView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct ObjectIdLabelModel {
    pub unit_id: ObjectIdentity,
}

impl From<&ObjectIdLabelView> for ObjectIdLabelModel {
    fn from(view: &ObjectIdLabelView) -> Self {
        let ObjectIdLabelView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for ObjectIdLabelModel {
    type Layer = PresentationLayer;
}

impl Model for ObjectIdLabelModel {
    type View = ObjectIdLabelView;
}
