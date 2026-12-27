use super::view::StrengthRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::AttributeStatistic;

#[derive(Props, Clone, PartialEq)]
pub struct StrengthRowModel {
    pub statistic: AttributeStatistic,
    pub is_primary: bool,
}

impl From<&StrengthRowView> for StrengthRowModel {
    fn from(view: &StrengthRowView) -> Self {
        let StrengthRowView {
            statistic,
            is_primary,
        } = view.clone();
        Self {
            statistic,
            is_primary,
        }
    }
}

impl Layer for StrengthRowModel {
    type Layer = PresentationLayer;
}

impl Model for StrengthRowModel {
    type View = StrengthRowView;
}
