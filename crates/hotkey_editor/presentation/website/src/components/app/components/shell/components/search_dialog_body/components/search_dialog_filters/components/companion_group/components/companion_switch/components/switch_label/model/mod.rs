use super::view::SwitchLabelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SwitchLabelModel {
    pub text: &'static str,
    pub popover_text: &'static str,
}

impl From<&SwitchLabelView> for SwitchLabelModel {
    fn from(view: &SwitchLabelView) -> Self {
        let SwitchLabelView { text, popover_text } = view.clone();
        Self { text, popover_text }
    }
}

impl Layer for SwitchLabelModel {
    type Layer = PresentationLayer;
}

impl Model for SwitchLabelModel {
    type View = SwitchLabelView;
}
