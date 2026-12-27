use crate::components::app::components::shell::components::shared::breadcrumbs::BreadcrumbView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ResolveSectionNavView {
    pub breadcrumbs: Vec<BreadcrumbView>,
}

impl Layer for ResolveSectionNavView {
    type Layer = PresentationLayer;
}

impl View for ResolveSectionNavView {}
