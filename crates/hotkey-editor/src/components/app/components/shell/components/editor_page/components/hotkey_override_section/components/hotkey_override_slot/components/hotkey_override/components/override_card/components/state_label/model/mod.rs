use super::view::StateLabelView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct StateLabelModel {
    pub text: Option<String>,
}

impl From<&StateLabelView> for StateLabelModel {
    fn from(view: &StateLabelView) -> Self {
        let StateLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for StateLabelModel {
    type Layer = PresentationLayer;
}

impl Model for StateLabelModel {
    type View = StateLabelView;
}
