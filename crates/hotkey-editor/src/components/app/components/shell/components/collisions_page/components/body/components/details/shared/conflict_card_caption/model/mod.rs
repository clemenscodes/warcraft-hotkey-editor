use super::view::ConflictCardCaptionView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct ConflictCardCaptionModel {
    #[props(into)]
    pub text: String,
}

impl From<&ConflictCardCaptionView> for ConflictCardCaptionModel {
    fn from(view: &ConflictCardCaptionView) -> Self {
        let ConflictCardCaptionView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ConflictCardCaptionModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictCardCaptionModel {
    type View = ConflictCardCaptionView;
}
