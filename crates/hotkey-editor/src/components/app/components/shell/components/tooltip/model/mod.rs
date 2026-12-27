use super::state::{TooltipAnchor, TooltipPlacement};
use super::view::TooltipView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TooltipModel {
    pub text: String,
    #[props(default)]
    pub tooltip_position: TooltipPlacement,
    #[props(default)]
    pub anchor: TooltipAnchor,
}

impl From<&TooltipView> for TooltipModel {
    fn from(view: &TooltipView) -> Self {
        let TooltipView {
            text,
            tooltip_position,
            anchor,
        } = view.clone();
        Self {
            text,
            tooltip_position,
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
