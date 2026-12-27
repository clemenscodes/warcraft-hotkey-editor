use super::view::UnitNameRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitNameRowModel {
    pub unit_name: &'static str,
    pub has_hero_attributes: bool,
}

impl From<&UnitNameRowView> for UnitNameRowModel {
    fn from(view: &UnitNameRowView) -> Self {
        let UnitNameRowView {
            unit_name,
            has_hero_attributes,
        } = view.clone();
        Self {
            unit_name,
            has_hero_attributes,
        }
    }
}

impl Layer for UnitNameRowModel {
    type Layer = PresentationLayer;
}

impl Model for UnitNameRowModel {
    type View = UnitNameRowView;
}
