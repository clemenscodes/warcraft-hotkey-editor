use super::view::DefenseTypeRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::DefenseType;

#[derive(Props, Clone, PartialEq)]
pub struct DefenseTypeRowModel {
    pub value: DefenseType,
}

impl From<&DefenseTypeRowView> for DefenseTypeRowModel {
    fn from(view: &DefenseTypeRowView) -> Self {
        let DefenseTypeRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for DefenseTypeRowModel {
    type Layer = PresentationLayer;
}

impl Model for DefenseTypeRowModel {
    type View = DefenseTypeRowView;
}
