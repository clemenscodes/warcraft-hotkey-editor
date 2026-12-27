use super::view::BelowRightTooltipView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BelowRightTooltipModel {
    pub text: String,
}

impl From<&BelowRightTooltipView> for BelowRightTooltipModel {
    fn from(view: &BelowRightTooltipView) -> Self {
        let BelowRightTooltipView { text } = view.clone();
        Self { text }
    }
}

impl Layer for BelowRightTooltipModel {
    type Layer = PresentationLayer;
}

impl Model for BelowRightTooltipModel {
    type View = BelowRightTooltipView;
}
