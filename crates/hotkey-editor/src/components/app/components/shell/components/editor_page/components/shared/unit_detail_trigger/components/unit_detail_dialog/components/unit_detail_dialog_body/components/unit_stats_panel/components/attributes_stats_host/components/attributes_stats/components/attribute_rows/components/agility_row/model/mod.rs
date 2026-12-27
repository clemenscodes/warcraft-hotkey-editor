use super::view::AgilityRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::AttributeStatistic;

#[derive(Props, Clone, PartialEq)]
pub struct AgilityRowModel {
    pub statistic: AttributeStatistic,
    pub is_primary: bool,
}

impl From<&AgilityRowView> for AgilityRowModel {
    fn from(view: &AgilityRowView) -> Self {
        let AgilityRowView {
            statistic,
            is_primary,
        } = view.clone();
        Self {
            statistic,
            is_primary,
        }
    }
}

impl Layer for AgilityRowModel {
    type Layer = PresentationLayer;
}

impl Model for AgilityRowModel {
    type View = AgilityRowView;
}
