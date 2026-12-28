use super::view::EmptyStateLabelView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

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
