use dioxus::prelude::{Props, Signal};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryBreadcrumbsView {
    pub active_category: Signal<SystemHotkeyCategory>,
}

impl Layer for CategoryBreadcrumbsView {
    type Layer = PresentationLayer;
}

impl View for CategoryBreadcrumbsView {}
