use super::view::DamageRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::DamageRange;

#[derive(Props, Clone, PartialEq)]
pub struct DamageRowModel {
    pub value: DamageRange,
}

impl From<&DamageRowView> for DamageRowModel {
    fn from(view: &DamageRowView) -> Self {
        let DamageRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for DamageRowModel {
    type Layer = PresentationLayer;
}

impl Model for DamageRowModel {
    type View = DamageRowView;
}
