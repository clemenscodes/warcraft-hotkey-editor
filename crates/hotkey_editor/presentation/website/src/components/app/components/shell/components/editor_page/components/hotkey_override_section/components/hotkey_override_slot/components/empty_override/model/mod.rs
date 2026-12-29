use super::view::EmptyOverrideView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct EmptyOverrideModel {
    pub message: String,
}

impl From<&EmptyOverrideView> for EmptyOverrideModel {
    fn from(view: &EmptyOverrideView) -> Self {
        let EmptyOverrideView { message } = view.clone();
        Self { message }
    }
}

impl Layer for EmptyOverrideModel {
    type Layer = PresentationLayer;
}

impl Model for EmptyOverrideModel {
    type View = EmptyOverrideView;
}
