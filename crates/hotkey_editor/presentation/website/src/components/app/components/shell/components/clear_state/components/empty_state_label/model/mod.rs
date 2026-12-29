use super::view::EmptyStateLabelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct EmptyStateLabelModel {
    pub text: String,
}

impl From<&EmptyStateLabelView> for EmptyStateLabelModel {
    fn from(view: &EmptyStateLabelView) -> Self {
        let EmptyStateLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for EmptyStateLabelModel {
    type Layer = PresentationLayer;
}

impl Model for EmptyStateLabelModel {
    type View = EmptyStateLabelView;
}
