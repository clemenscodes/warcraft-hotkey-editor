use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct UpgradeSectionHeaderLabelColumnView {
    pub text: Option<String>,
}

impl Layer for UpgradeSectionHeaderLabelColumnView {
    type Layer = PresentationLayer;
}

impl View for UpgradeSectionHeaderLabelColumnView {}
