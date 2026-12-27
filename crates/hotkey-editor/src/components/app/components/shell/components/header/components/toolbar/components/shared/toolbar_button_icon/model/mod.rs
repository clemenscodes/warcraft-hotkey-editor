use super::view::ToolbarButtonIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ToolbarButtonIconModel {
    pub icon: &'static str,
}

impl From<&ToolbarButtonIconView> for ToolbarButtonIconModel {
    fn from(view: &ToolbarButtonIconView) -> Self {
        let ToolbarButtonIconView { icon } = view.clone();
        Self { icon }
    }
}

impl Layer for ToolbarButtonIconModel {
    type Layer = PresentationLayer;
}

impl Model for ToolbarButtonIconModel {
    type View = ToolbarButtonIconView;
}
