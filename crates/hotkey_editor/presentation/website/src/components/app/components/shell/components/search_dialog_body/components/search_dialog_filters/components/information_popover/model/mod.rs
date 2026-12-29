use super::view::InformationPopoverView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct InformationPopoverModel {
    pub text: &'static str,
}

impl From<&InformationPopoverView> for InformationPopoverModel {
    fn from(view: &InformationPopoverView) -> Self {
        let InformationPopoverView { text } = view.clone();
        Self { text }
    }
}

impl Layer for InformationPopoverModel {
    type Layer = PresentationLayer;
}

impl Model for InformationPopoverModel {
    type View = InformationPopoverView;
}
