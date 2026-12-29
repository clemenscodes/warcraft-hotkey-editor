use super::super::super::presentation::SystemHotkeysCategoryTabDescriptor;
use super::view::ClosedBreadcrumbsMenuView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
