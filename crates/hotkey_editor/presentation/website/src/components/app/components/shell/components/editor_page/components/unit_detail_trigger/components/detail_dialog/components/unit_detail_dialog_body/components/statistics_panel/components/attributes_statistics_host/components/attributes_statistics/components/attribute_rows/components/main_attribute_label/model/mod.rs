use super::view::MainAttributeLabelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MainAttributeLabelModel {
    pub text: String,
}

impl From<&MainAttributeLabelView> for MainAttributeLabelModel {
    fn from(view: &MainAttributeLabelView) -> Self {
        let MainAttributeLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for MainAttributeLabelModel {
    type Layer = PresentationLayer;
}

impl Model for MainAttributeLabelModel {
    type View = MainAttributeLabelView;
}
