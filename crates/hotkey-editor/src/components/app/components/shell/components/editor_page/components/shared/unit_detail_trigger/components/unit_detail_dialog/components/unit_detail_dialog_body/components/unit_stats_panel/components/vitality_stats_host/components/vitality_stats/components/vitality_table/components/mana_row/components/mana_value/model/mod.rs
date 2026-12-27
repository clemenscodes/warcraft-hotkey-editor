use super::view::ManaValueView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::Mana;

#[derive(Props, Clone, PartialEq)]
pub struct ManaValueModel {
    pub value: Mana,
}

impl From<&ManaValueView> for ManaValueModel {
    fn from(view: &ManaValueView) -> Self {
        let ManaValueView { value } = view.clone();
        Self { value }
    }
}

impl Layer for ManaValueModel {
    type Layer = PresentationLayer;
}

impl Model for ManaValueModel {
    type View = ManaValueView;
}
