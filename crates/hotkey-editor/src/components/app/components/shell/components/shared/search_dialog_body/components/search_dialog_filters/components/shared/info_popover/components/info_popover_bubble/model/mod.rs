use super::view::InfoPopoverBubbleView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct InfoPopoverBubbleModel {
    pub text: &'static str,
    pub leaving: bool,
}

impl From<&InfoPopoverBubbleView> for InfoPopoverBubbleModel {
    fn from(view: &InfoPopoverBubbleView) -> Self {
        let InfoPopoverBubbleView { text, leaving } = view.clone();
        Self { text, leaving }
    }
}

impl Layer for InfoPopoverBubbleModel {
    type Layer = PresentationLayer;
}

impl Model for InfoPopoverBubbleModel {
    type View = InfoPopoverBubbleView;
}
