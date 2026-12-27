use super::view::BrandTitleView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BrandTitleModel {
    pub title: &'static str,
}

impl From<&BrandTitleView> for BrandTitleModel {
    fn from(view: &BrandTitleView) -> Self {
        let BrandTitleView { title } = view.clone();
        Self { title }
    }
}

impl Layer for BrandTitleModel {
    type Layer = PresentationLayer;
}

impl Model for BrandTitleModel {
    type View = BrandTitleView;
}
