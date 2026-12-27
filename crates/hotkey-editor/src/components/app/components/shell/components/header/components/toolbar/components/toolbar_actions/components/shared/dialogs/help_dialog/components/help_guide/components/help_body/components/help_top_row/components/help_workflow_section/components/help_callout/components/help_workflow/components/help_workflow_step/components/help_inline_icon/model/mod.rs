use super::view::HelpInlineIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HelpInlineIconModel {
    pub icon: &'static str,
}

impl From<&HelpInlineIconView> for HelpInlineIconModel {
    fn from(view: &HelpInlineIconView) -> Self {
        let HelpInlineIconView { icon } = view.clone();
        Self { icon }
    }
}

impl Layer for HelpInlineIconModel {
    type Layer = PresentationLayer;
}

impl Model for HelpInlineIconModel {
    type View = HelpInlineIconView;
}
