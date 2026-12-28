use super::view::IntelligenceRowView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::AttributeStatistic;

#[derive(Clone, PartialEq)]
pub struct IntelligenceRowModel {
    pub statistic: AttributeStatistic,
    pub priority_state: bool,
}

impl From<&IntelligenceRowView> for IntelligenceRowModel {
    fn from(view: &IntelligenceRowView) -> Self {
        let IntelligenceRowView {
            statistic,
            priority_state,
        } = view.clone();
        Self {
            statistic,
            priority_state,
        }
    }
}

impl Layer for IntelligenceRowModel {
    type Layer = PresentationLayer;
}

impl Model for IntelligenceRowModel {
    type View = IntelligenceRowView;
}
