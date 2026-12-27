use super::view::AboveCenterTooltipView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AboveCenterTooltipModel {
    pub text: String,
}

impl From<&AboveCenterTooltipView> for AboveCenterTooltipModel {
    fn from(view: &AboveCenterTooltipView) -> Self {
        let AboveCenterTooltipView { text } = view.clone();
        Self { text }
    }
}

impl Layer for AboveCenterTooltipModel {
    type Layer = PresentationLayer;
}

impl Model for AboveCenterTooltipModel {
    type View = AboveCenterTooltipView;
}
