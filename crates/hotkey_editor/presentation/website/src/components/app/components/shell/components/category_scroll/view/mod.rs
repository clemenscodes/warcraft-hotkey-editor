use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::unit::listing::UnitGroup;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryScrollView {
    pub groups: Vec<UnitGroup>,
}

impl Layer for CategoryScrollView {
    type Layer = PresentationLayer;
}

impl View for CategoryScrollView {}
