use super::view::AboveRightTooltipView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AboveRightTooltipModel {
    pub text: String,
}

impl From<&AboveRightTooltipView> for AboveRightTooltipModel {
    fn from(view: &AboveRightTooltipView) -> Self {
        let AboveRightTooltipView { text } = view.clone();
        Self { text }
    }
}

impl Layer for AboveRightTooltipModel {
    type Layer = PresentationLayer;
}

impl Model for AboveRightTooltipModel {
    type View = AboveRightTooltipView;
}
