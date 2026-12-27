use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::SystemHotkeysCategory;

#[derive(Clone, PartialEq)]
pub struct CategoryHotkeysView {
    pub category: SystemHotkeysCategory,
}

impl Layer for CategoryHotkeysView {
    type Layer = PresentationLayer;
}

impl View for CategoryHotkeysView {}
