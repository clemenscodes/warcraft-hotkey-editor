use super::view::StrengthRowView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::AttributeStatistic;

#[derive(Clone, PartialEq)]
pub struct StrengthRowModel {
    pub statistic: AttributeStatistic,
    pub priority_state: bool,
}

impl From<&StrengthRowView> for StrengthRowModel {
    fn from(view: &StrengthRowView) -> Self {
        let StrengthRowView {
            statistic,
            priority_state,
        } = view.clone();
        Self {
            statistic,
            priority_state,
        }
    }
}

impl Layer for StrengthRowModel {
    type Layer = PresentationLayer;
}

impl Model for StrengthRowModel {
    type View = StrengthRowView;
}
