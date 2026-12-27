use super::view::ArmorRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::ArmorFigure as Armor;

#[derive(Props, Clone, PartialEq)]
pub struct ArmorRowModel {
    pub value: Armor,
}

impl From<&ArmorRowView> for ArmorRowModel {
    fn from(view: &ArmorRowView) -> Self {
        let ArmorRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for ArmorRowModel {
    type Layer = PresentationLayer;
}

impl Model for ArmorRowModel {
    type View = ArmorRowView;
}
