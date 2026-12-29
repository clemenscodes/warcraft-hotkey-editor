use super::view::SystemSlotLabelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SystemSlotLabelModel {
    pub text: String,
}

impl From<&SystemSlotLabelView> for SystemSlotLabelModel {
    fn from(view: &SystemSlotLabelView) -> Self {
        let SystemSlotLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for SystemSlotLabelModel {
    type Layer = PresentationLayer;
}

impl Model for SystemSlotLabelModel {
    type View = SystemSlotLabelView;
}
