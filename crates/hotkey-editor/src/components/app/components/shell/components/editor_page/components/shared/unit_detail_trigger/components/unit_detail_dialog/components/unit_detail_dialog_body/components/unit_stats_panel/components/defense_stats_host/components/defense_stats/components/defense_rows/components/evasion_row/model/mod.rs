use super::view::EvasionRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::Evasion;

#[derive(Props, Clone, PartialEq)]
pub struct EvasionRowModel {
    pub value: Evasion,
}

impl From<&EvasionRowView> for EvasionRowModel {
    fn from(view: &EvasionRowView) -> Self {
        let EvasionRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for EvasionRowModel {
    type Layer = PresentationLayer;
}

impl Model for EvasionRowModel {
    type View = EvasionRowView;
}
