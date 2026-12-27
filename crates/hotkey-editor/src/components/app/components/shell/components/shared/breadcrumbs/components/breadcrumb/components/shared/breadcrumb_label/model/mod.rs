use super::view::BreadcrumbLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbLabelModel {
    #[props(into)]
    pub text: String,
}

impl From<&BreadcrumbLabelView> for BreadcrumbLabelModel {
    fn from(view: &BreadcrumbLabelView) -> Self {
        let BreadcrumbLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for BreadcrumbLabelModel {
    type Layer = PresentationLayer;
}

impl Model for BreadcrumbLabelModel {
    type View = BreadcrumbLabelView;
}
