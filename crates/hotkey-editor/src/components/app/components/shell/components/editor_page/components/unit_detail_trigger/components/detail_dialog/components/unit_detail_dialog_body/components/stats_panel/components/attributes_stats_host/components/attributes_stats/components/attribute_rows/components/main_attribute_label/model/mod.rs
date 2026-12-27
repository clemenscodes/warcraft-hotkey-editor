use super::view::MainAttributeLabelView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MainAttributeLabelModel {
    #[props(into)]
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
