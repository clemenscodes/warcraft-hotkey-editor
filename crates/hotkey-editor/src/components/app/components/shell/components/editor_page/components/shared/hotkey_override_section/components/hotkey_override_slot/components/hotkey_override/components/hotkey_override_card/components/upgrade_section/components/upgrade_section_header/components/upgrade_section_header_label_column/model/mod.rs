use super::view::UpgradeSectionHeaderLabelColumnView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UpgradeSectionHeaderLabelColumnModel {
    pub text: Option<String>,
}

impl From<&UpgradeSectionHeaderLabelColumnView> for UpgradeSectionHeaderLabelColumnModel {
    fn from(view: &UpgradeSectionHeaderLabelColumnView) -> Self {
        let UpgradeSectionHeaderLabelColumnView { text } = view.clone();
        Self { text }
    }
}

impl Layer for UpgradeSectionHeaderLabelColumnModel {
    type Layer = PresentationLayer;
}

impl Model for UpgradeSectionHeaderLabelColumnModel {
    type View = UpgradeSectionHeaderLabelColumnView;
}
