use super::view::MutedStatGainView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MutedStatGainModel {
    #[props(into)]
    pub text: String,
}

impl From<&MutedStatGainView> for MutedStatGainModel {
    fn from(view: &MutedStatGainView) -> Self {
        let MutedStatGainView { text } = view.clone();
        Self { text }
    }
}

impl Layer for MutedStatGainModel {
    type Layer = PresentationLayer;
}

impl Model for MutedStatGainModel {
    type View = MutedStatGainView;
}
