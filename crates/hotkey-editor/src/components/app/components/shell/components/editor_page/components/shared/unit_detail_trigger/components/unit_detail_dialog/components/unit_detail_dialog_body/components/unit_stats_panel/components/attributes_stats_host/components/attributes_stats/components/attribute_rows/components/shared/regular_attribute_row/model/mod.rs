use super::view::RegularAttributeRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::{AttributeStatistic, Gain};

#[derive(Props, Clone, PartialEq)]
pub struct RegularAttributeRowModel {
    pub statistic: AttributeStatistic,
    pub growth: Gain,
    pub label: String,
}

impl From<&RegularAttributeRowView> for RegularAttributeRowModel {
    fn from(view: &RegularAttributeRowView) -> Self {
        let RegularAttributeRowView {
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

impl Layer for RegularAttributeRowModel {
    type Layer = PresentationLayer;
}

impl Model for RegularAttributeRowModel {
    type View = RegularAttributeRowView;
}
