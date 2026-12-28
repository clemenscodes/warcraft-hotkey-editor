use dioxus::prelude::{Props, Signal};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_hotkey::SystemHotkeyCategory;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryBreadcrumbsView {
    pub active_category: Signal<SystemHotkeyCategory>,
}

impl Layer for CategoryBreadcrumbsView {
    type Layer = PresentationLayer;
}

impl View for CategoryBreadcrumbsView {}
