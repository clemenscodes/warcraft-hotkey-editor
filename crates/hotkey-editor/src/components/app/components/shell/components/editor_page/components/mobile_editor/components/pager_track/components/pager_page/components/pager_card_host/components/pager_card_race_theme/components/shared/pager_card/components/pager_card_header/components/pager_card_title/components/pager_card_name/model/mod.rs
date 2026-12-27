use super::view::PagerCardNameView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PagerCardNameModel {
    #[props(into)]
    pub name: String,
}

impl From<&PagerCardNameView> for PagerCardNameModel {
    fn from(view: &PagerCardNameView) -> Self {
        let PagerCardNameView { name } = view.clone();
        Self { name }
    }
}

impl Layer for PagerCardNameModel {
    type Layer = PresentationLayer;
}

impl Model for PagerCardNameModel {
    type View = PagerCardNameView;
}
