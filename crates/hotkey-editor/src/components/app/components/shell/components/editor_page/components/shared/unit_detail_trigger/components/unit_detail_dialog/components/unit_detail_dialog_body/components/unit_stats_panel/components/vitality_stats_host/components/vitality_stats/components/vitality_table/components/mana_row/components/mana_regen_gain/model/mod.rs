use super::view::ManaRegenGainView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::ManaRegen;

#[derive(Props, Clone, PartialEq)]
pub struct ManaRegenGainModel {
    pub value: ManaRegen,
}

impl From<&ManaRegenGainView> for ManaRegenGainModel {
    fn from(view: &ManaRegenGainView) -> Self {
        let ManaRegenGainView { value } = view.clone();
        Self { value }
    }
}

impl Layer for ManaRegenGainModel {
    type Layer = PresentationLayer;
}

impl Model for ManaRegenGainModel {
    type View = ManaRegenGainView;
}
