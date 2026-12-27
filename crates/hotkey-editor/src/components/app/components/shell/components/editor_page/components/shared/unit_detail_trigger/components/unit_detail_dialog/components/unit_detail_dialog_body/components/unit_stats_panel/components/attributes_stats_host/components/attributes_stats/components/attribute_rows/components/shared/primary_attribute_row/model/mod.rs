use super::view::PrimaryAttributeRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::{AttributeStatistic, Gain};

#[derive(Props, Clone, PartialEq)]
pub struct PrimaryAttributeRowModel {
    pub statistic: AttributeStatistic,
    pub growth: Gain,
    pub label: String,
}

impl From<&PrimaryAttributeRowView> for PrimaryAttributeRowModel {
    fn from(view: &PrimaryAttributeRowView) -> Self {
        let PrimaryAttributeRowView {
            statistic,
            growth,
            label,
        } = view.clone();
        Self {
            statistic,
            growth,
            label,
        }
    }
}

impl Layer for PrimaryAttributeRowModel {
    type Layer = PresentationLayer;
}

impl Model for PrimaryAttributeRowModel {
    type View = PrimaryAttributeRowView;
}
