use super::view::BelowLeftTooltipView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BelowLeftTooltipModel {
    pub text: String,
}

impl From<&BelowLeftTooltipView> for BelowLeftTooltipModel {
    fn from(view: &BelowLeftTooltipView) -> Self {
        let BelowLeftTooltipView { text } = view.clone();
        Self { text }
    }
}

impl Layer for BelowLeftTooltipModel {
    type Layer = PresentationLayer;
}

impl Model for BelowLeftTooltipModel {
    type View = BelowLeftTooltipView;
}
