use super::view::DefenseTypeRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_combat::DefenseType;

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
