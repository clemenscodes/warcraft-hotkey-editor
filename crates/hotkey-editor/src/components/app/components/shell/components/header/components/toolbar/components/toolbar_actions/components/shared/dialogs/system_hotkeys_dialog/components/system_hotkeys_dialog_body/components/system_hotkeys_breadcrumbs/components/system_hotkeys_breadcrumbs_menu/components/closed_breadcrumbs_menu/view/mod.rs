use super::super::super::presentation::SystemHotkeysCategoryTabDescriptor;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ClosedBreadcrumbsMenuView {
    pub(crate) tabs: Vec<SystemHotkeysCategoryTabDescriptor>,
}

impl Layer for ClosedBreadcrumbsMenuView {
    type Layer = PresentationLayer;
}

impl View for ClosedBreadcrumbsMenuView {}
