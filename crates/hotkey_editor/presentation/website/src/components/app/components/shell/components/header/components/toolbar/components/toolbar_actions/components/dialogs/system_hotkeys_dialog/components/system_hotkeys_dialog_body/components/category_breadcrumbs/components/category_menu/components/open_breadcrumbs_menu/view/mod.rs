use super::super::super::presentation::SystemHotkeysCategoryTabDescriptor;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct OpenBreadcrumbsMenuView {
    pub(crate) tabs: Vec<SystemHotkeysCategoryTabDescriptor>,
}

impl Layer for OpenBreadcrumbsMenuView {
    type Layer = PresentationLayer;
}

impl View for OpenBreadcrumbsMenuView {}
