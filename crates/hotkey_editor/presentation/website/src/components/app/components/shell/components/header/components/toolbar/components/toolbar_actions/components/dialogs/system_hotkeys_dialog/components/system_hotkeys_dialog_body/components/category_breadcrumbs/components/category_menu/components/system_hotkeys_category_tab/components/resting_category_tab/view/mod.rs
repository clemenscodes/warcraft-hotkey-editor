use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct RestingCategoryTabView {
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for RestingCategoryTabView {
    type Layer = PresentationLayer;
}

impl View for RestingCategoryTabView {}
