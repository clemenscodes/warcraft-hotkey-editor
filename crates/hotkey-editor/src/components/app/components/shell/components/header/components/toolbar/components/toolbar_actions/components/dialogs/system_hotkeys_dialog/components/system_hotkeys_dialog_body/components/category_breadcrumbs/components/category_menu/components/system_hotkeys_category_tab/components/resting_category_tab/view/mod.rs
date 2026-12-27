use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct RestingCategoryTabView {
    pub label: String,
    pub on_click: EventHandler<MouseEvent>,
}

impl Layer for RestingCategoryTabView {
    type Layer = PresentationLayer;
}

impl View for RestingCategoryTabView {}
