use super::view::InfoPopoverBubbleView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct InfoPopoverBubbleModel {
    pub text: &'static str,
    pub departure_state: bool,
}

impl From<&InfoPopoverBubbleView> for InfoPopoverBubbleModel {
    fn from(view: &InfoPopoverBubbleView) -> Self {
        let InfoPopoverBubbleView {
            text,
            departure_state,
        } = view.clone();
        Self {
            text,
            departure_state,
        }
    }
}

impl Layer for InfoPopoverBubbleModel {
    type Layer = PresentationLayer;
}

impl Model for InfoPopoverBubbleModel {
    type View = InfoPopoverBubbleView;
}
