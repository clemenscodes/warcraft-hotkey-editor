use super::view::SourceObjectIdView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;
#[derive(Props, Clone, PartialEq)]
pub struct SourceObjectIdModel {
    pub unit_id: ObjectIdentity,
}

impl From<&SourceObjectIdView> for SourceObjectIdModel {
    fn from(view: &SourceObjectIdView) -> Self {
        let SourceObjectIdView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for SourceObjectIdModel {
    type Layer = PresentationLayer;
}

impl Model for SourceObjectIdModel {
    type View = SourceObjectIdView;
}
