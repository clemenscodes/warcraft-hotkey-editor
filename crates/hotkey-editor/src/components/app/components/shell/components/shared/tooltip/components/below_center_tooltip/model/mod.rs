use super::view::BelowCenterTooltipView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BelowCenterTooltipModel {
    pub text: String,
}

impl From<&BelowCenterTooltipView> for BelowCenterTooltipModel {
    fn from(view: &BelowCenterTooltipView) -> Self {
        let BelowCenterTooltipView { text } = view.clone();
        Self { text }
    }
}

impl Layer for BelowCenterTooltipModel {
    type Layer = PresentationLayer;
}

impl Model for BelowCenterTooltipModel {
    type View = BelowCenterTooltipView;
}
