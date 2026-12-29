use super::view::TierLabelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct TierLabelModel {
    pub text: String,
}

impl From<&TierLabelView> for TierLabelModel {
    fn from(view: &TierLabelView) -> Self {
        let text = view.text.clone();
        Self { text }
    }
}

impl Layer for TierLabelModel {
    type Layer = PresentationLayer;
}

impl Model for TierLabelModel {
    type View = TierLabelView;
}
