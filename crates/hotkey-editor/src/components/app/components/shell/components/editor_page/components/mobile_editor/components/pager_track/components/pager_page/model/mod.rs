use super::view::PagerPageView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct PagerPageModel {
    pub unit_ids: Vec<WarcraftObjectId>,
}

impl From<&PagerPageView> for PagerPageModel {
    fn from(view: &PagerPageView) -> Self {
        let PagerPageView { unit_ids } = view.clone();
        Self { unit_ids }
    }
}

impl Layer for PagerPageModel {
    type Layer = PresentationLayer;
}

impl Model for PagerPageModel {
    type View = PagerPageView;
}
