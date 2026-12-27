use dioxus::prelude::Signal;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::SystemHotkeysCategory;

#[derive(Clone, PartialEq)]
pub struct CategoryBreadcrumbsView {
    pub active_category: Signal<SystemHotkeysCategory>,
}

impl Layer for CategoryBreadcrumbsView {
    type Layer = PresentationLayer;
}

impl View for CategoryBreadcrumbsView {}
