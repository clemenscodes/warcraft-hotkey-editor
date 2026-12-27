use super::view::AttackTypeRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::AttackType;

#[derive(Props, Clone, PartialEq)]
pub struct AttackTypeRowModel {
    pub value: AttackType,
}

impl From<&AttackTypeRowView> for AttackTypeRowModel {
    fn from(view: &AttackTypeRowView) -> Self {
        let AttackTypeRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for AttackTypeRowModel {
    type Layer = PresentationLayer;
}

impl Model for AttackTypeRowModel {
    type View = AttackTypeRowView;
}
