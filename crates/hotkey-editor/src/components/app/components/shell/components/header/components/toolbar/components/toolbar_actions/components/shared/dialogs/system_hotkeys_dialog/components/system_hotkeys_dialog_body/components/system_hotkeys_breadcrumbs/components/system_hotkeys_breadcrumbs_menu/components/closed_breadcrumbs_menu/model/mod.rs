use super::super::super::presentation::SystemHotkeysCategoryTabDescriptor;
use super::view::ClosedBreadcrumbsMenuView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ClosedBreadcrumbsMenuModel {
    pub(crate) tabs: Vec<SystemHotkeysCategoryTabDescriptor>,
}

impl From<&ClosedBreadcrumbsMenuView> for ClosedBreadcrumbsMenuModel {
    fn from(view: &ClosedBreadcrumbsMenuView) -> Self {
        let ClosedBreadcrumbsMenuView { tabs } = view.clone();
        Self { tabs }
    }
}

impl Layer for ClosedBreadcrumbsMenuModel {
    type Layer = PresentationLayer;
}

impl Model for ClosedBreadcrumbsMenuModel {
    type View = ClosedBreadcrumbsMenuView;
}
