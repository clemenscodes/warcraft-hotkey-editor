use dioxus::prelude::Signal;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::SystemHotkeysCategory;

#[derive(Clone, PartialEq)]
pub struct SystemHotkeysBreadcrumbsView {
    pub active_category: Signal<SystemHotkeysCategory>,
}

impl Layer for SystemHotkeysBreadcrumbsView {
    type Layer = PresentationLayer;
}

impl View for SystemHotkeysBreadcrumbsView {}
