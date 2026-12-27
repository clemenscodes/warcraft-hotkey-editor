use super::super::super::presentation::SystemHotkeysCategoryTabDescriptor;
use super::view::OpenBreadcrumbsMenuView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct OpenBreadcrumbsMenuModel {
    pub(crate) tabs: Vec<SystemHotkeysCategoryTabDescriptor>,
}

impl From<&OpenBreadcrumbsMenuView> for OpenBreadcrumbsMenuModel {
    fn from(view: &OpenBreadcrumbsMenuView) -> Self {
        let OpenBreadcrumbsMenuView { tabs } = view.clone();
        Self { tabs }
    }
}

impl Layer for OpenBreadcrumbsMenuModel {
    type Layer = PresentationLayer;
}

impl Model for OpenBreadcrumbsMenuModel {
    type View = OpenBreadcrumbsMenuView;
}
