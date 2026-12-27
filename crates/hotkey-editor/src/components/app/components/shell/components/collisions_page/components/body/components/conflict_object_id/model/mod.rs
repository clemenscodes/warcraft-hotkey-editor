use super::view::ConflictObjectIdView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictObjectIdModel {
    pub object_id: ObjectIdentity,
}

impl From<&ConflictObjectIdView> for ConflictObjectIdModel {
    fn from(view: &ConflictObjectIdView) -> Self {
        let ConflictObjectIdView { object_id } = view.clone();
        Self { object_id }
    }
}

impl Layer for ConflictObjectIdModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictObjectIdModel {
    type View = ConflictObjectIdView;
}
