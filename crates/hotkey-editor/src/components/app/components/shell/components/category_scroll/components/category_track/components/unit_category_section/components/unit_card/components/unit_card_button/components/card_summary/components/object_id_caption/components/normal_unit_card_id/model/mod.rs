use super::view::NormalUnitCardIdView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct NormalUnitCardIdModel {
    pub unit_id: ObjectIdentity,
}

impl From<&NormalUnitCardIdView> for NormalUnitCardIdModel {
    fn from(view: &NormalUnitCardIdView) -> Self {
        let NormalUnitCardIdView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for NormalUnitCardIdModel {
    type Layer = PresentationLayer;
}

impl Model for NormalUnitCardIdModel {
    type View = NormalUnitCardIdView;
}
