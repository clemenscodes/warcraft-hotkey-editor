use super::state::{TooltipAnchor, TooltipPlacement};
use super::view::TooltipView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TooltipModel {
    pub text: String,
    #[props(default)]
    pub placement: TooltipPlacement,
    #[props(default)]
    pub anchor: TooltipAnchor,
}

impl From<&TooltipView> for TooltipModel {
    fn from(view: &TooltipView) -> Self {
        let TooltipView {
            text,
            placement,
            anchor,
        } = view.clone();
        Self {
            text,
            placement,
            anchor,
        }
    }
}

impl Layer for TooltipModel {
    type Layer = PresentationLayer;
}

impl Model for TooltipModel {
    type View = TooltipView;
}
