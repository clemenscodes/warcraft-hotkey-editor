use super::view::PagerPageView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct PagerPageModel {
    pub unit_ids: Vec<ObjectIdentity>,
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
