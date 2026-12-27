use super::view::ManaRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::{Mana, ManaRegen};

#[derive(Props, Clone, PartialEq)]
pub struct ManaRowModel {
    pub value: Mana,
    pub regen: ManaRegen,
}

impl From<&ManaRowView> for ManaRowModel {
    fn from(view: &ManaRowView) -> Self {
        let ManaRowView { value, regen } = view.clone();
        Self { value, regen }
    }
}

impl Layer for ManaRowModel {
    type Layer = PresentationLayer;
}

impl Model for ManaRowModel {
    type View = ManaRowView;
}
