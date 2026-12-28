use crate::components::app::components::shell::components::breadcrumbs::Breadcrumb;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionKindNavigationView {
    pub breadcrumbs: Vec<Breadcrumb>,
}

impl Layer for CollisionKindNavigationView {
    type Layer = PresentationLayer;
}

impl View for CollisionKindNavigationView {}
