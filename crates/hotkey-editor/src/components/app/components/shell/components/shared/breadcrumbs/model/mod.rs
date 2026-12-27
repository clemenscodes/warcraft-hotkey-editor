use super::BreadcrumbView;
use super::view::BreadcrumbsView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbsModel {
    pub breadcrumbs: Vec<BreadcrumbView>,
    pub aria_label: &'static str,
}

impl From<&BreadcrumbsView> for BreadcrumbsModel {
    fn from(view: &BreadcrumbsView) -> Self {
        let BreadcrumbsView {
            breadcrumbs,
            aria_label,
        } = view.clone();
        Self {
            breadcrumbs,
            aria_label,
        }
    }
}

impl Layer for BreadcrumbsModel {
    type Layer = PresentationLayer;
}

impl Model for BreadcrumbsModel {
    type View = BreadcrumbsView;
}
