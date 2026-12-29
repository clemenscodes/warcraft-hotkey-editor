use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ItemLabelView {
    pub text: String,
}

impl Layer for ItemLabelView {
    type Layer = PresentationLayer;
}

impl View for ItemLabelView {}
