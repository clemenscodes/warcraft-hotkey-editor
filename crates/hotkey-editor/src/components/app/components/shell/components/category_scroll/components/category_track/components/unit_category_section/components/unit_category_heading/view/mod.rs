use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitCategoryHeadingView {
    pub label: String,
    pub collapse_state: bool,
    pub on_toggle: EventHandler<MouseEvent>,
}

impl Layer for UnitCategoryHeadingView {
    type Layer = PresentationLayer;
}

impl View for UnitCategoryHeadingView {}
