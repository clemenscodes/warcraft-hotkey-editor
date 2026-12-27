use super::view::MutedManaRegenGainView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MutedManaRegenGainModel {
    #[props(into)]
    pub text: String,
}

impl From<&MutedManaRegenGainView> for MutedManaRegenGainModel {
    fn from(view: &MutedManaRegenGainView) -> Self {
        let MutedManaRegenGainView { text } = view.clone();
        Self { text }
    }
}

impl Layer for MutedManaRegenGainModel {
    type Layer = PresentationLayer;
}

impl Model for MutedManaRegenGainModel {
    type View = MutedManaRegenGainView;
}
