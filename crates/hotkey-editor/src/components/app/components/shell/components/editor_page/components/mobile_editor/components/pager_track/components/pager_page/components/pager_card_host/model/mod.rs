use super::view::PagerCardHostView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct PagerCardHostModel {
    pub unit_id: ObjectIdentity,
}

impl From<&PagerCardHostView> for PagerCardHostModel {
    fn from(view: &PagerCardHostView) -> Self {
        let PagerCardHostView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for PagerCardHostModel {
    type Layer = PresentationLayer;
}

impl Model for PagerCardHostModel {
    type View = PagerCardHostView;
}
