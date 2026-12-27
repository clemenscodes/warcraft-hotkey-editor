use super::view::PagerCardIdView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct PagerCardIdModel {
    pub unit_id: WarcraftObjectId,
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
