use super::view::PagerCardIdView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct PagerCardIdModel {
    pub unit_id: ObjectIdentity,
}

impl From<&PagerCardIdView> for PagerCardIdModel {
    fn from(view: &PagerCardIdView) -> Self {
        let PagerCardIdView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for PagerCardIdModel {
    type Layer = PresentationLayer;
}

impl Model for PagerCardIdModel {
    type View = PagerCardIdView;
}
