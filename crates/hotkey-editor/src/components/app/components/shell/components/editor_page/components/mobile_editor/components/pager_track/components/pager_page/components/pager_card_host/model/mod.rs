use super::view::PagerCardHostView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct PagerCardHostModel {
    pub unit_id: WarcraftObjectId,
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
