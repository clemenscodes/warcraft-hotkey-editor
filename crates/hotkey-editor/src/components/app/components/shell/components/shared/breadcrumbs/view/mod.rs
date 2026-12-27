use super::BreadcrumbView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct BreadcrumbsView {
    pub breadcrumbs: Vec<BreadcrumbView>,
    pub aria_label: &'static str,
}

impl Layer for BreadcrumbsView {
    type Layer = PresentationLayer;
}

impl View for BreadcrumbsView {}
