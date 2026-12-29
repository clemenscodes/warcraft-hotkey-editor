use super::view::InformationPopoverBubbleView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct InformationPopoverBubbleModel {
    pub text: &'static str,
    pub departure_state: bool,
}

impl From<&InformationPopoverBubbleView> for InformationPopoverBubbleModel {
    fn from(view: &InformationPopoverBubbleView) -> Self {
        let InformationPopoverBubbleView {
            text,
            departure_state,
        } = view.clone();
        Self {
            text,
            departure_state,
        }
    }
}

impl Layer for InformationPopoverBubbleModel {
    type Layer = PresentationLayer;
}

impl Model for InformationPopoverBubbleModel {
    type View = InformationPopoverBubbleView;
}
