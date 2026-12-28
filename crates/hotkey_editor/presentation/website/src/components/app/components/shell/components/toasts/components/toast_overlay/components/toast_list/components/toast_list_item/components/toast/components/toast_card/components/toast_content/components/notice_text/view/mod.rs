use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct NoticeTextView {
    pub description: Option<String>,
}

impl Layer for NoticeTextView {
    type Layer = PresentationLayer;
}

impl View for NoticeTextView {}
