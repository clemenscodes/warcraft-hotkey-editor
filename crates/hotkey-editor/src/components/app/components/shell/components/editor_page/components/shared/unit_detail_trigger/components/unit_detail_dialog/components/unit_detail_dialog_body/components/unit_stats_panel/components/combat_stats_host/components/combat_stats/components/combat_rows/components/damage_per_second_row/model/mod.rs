use super::view::DamagePerSecondRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::DamagePerSecond;

#[derive(Props, Clone, PartialEq)]
pub struct DamagePerSecondRowModel {
    pub value: Option<DamagePerSecond>,
}

impl From<&DamagePerSecondRowView> for DamagePerSecondRowModel {
    fn from(view: &DamagePerSecondRowView) -> Self {
        let DamagePerSecondRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for DamagePerSecondRowModel {
    type Layer = PresentationLayer;
}

impl Model for DamagePerSecondRowModel {
    type View = DamagePerSecondRowView;
}
