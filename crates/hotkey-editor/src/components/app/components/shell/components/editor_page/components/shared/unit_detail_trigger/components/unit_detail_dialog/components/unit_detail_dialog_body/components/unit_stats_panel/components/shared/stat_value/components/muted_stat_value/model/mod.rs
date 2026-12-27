use super::view::MutedStatValueView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MutedStatValueModel {
    #[props(into)]
    pub text: String,
}

impl From<&MutedStatValueView> for MutedStatValueModel {
    fn from(view: &MutedStatValueView) -> Self {
        let MutedStatValueView { text } = view.clone();
        Self { text }
    }
}

impl Layer for MutedStatValueModel {
    type Layer = PresentationLayer;
}

impl Model for MutedStatValueModel {
    type View = MutedStatValueView;
}
