use super::view::ManaRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::Mana;
use warcraft_core_statistics::ManaRegeneration;

#[derive(Props, Clone, PartialEq)]
pub struct ManaRowModel {
    pub value: Mana,
    pub regen: ManaRegeneration,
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
