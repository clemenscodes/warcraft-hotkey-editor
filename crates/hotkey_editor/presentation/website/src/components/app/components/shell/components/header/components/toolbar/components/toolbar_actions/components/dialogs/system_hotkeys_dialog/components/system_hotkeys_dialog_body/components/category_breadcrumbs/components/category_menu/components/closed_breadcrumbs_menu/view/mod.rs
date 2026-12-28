use super::super::super::presentation::SystemHotkeysCategoryTabDescriptor;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ClosedBreadcrumbsMenuView {
    pub(crate) tabs: Vec<SystemHotkeysCategoryTabDescriptor>,
}

impl Layer for ClosedBreadcrumbsMenuView {
    type Layer = PresentationLayer;
}

impl View for ClosedBreadcrumbsMenuView {}
