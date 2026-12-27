use super::view::TileLabelView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TileLabelModel {
    pub text: Option<String>,
}

impl From<&TileLabelView> for TileLabelModel {
    fn from(view: &TileLabelView) -> Self {
        let TileLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for TileLabelModel {
    type Layer = PresentationLayer;
}

impl Model for TileLabelModel {
    type View = TileLabelView;
}
