use super::view::BreadcrumbCountView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbCountModel {
    pub count: usize,
}

impl From<&BreadcrumbCountView> for BreadcrumbCountModel {
    fn from(view: &BreadcrumbCountView) -> Self {
        let BreadcrumbCountView { count } = view.clone();
        Self { count }
    }
}

impl Layer for BreadcrumbCountModel {
    type Layer = PresentationLayer;
}

impl Model for BreadcrumbCountModel {
    type View = BreadcrumbCountView;
}
