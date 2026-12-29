use super::super::super::presentation::SystemHotkeysCategoryTabDescriptor;
use super::view::OpenBreadcrumbsMenuView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
