use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::SystemHotkeysCategory;

#[derive(Clone, PartialEq)]
pub struct SystemHotkeysListViewView {
    pub category: SystemHotkeysCategory,
}

impl Layer for SystemHotkeysListViewView {
    type Layer = PresentationLayer;
}

impl View for SystemHotkeysListViewView {}
