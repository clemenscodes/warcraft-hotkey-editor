use super::view::ActiveStatGainView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveStatGainModel {
    #[props(into)]
    pub text: String,
}

impl From<&ActiveStatGainView> for ActiveStatGainModel {
    fn from(view: &ActiveStatGainView) -> Self {
        let ActiveStatGainView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ActiveStatGainModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveStatGainModel {
    type View = ActiveStatGainView;
}
