use super::view::AgilityRowView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::AttributeStatistic;

#[derive(Clone, PartialEq)]
pub struct AgilityRowModel {
    pub statistic: AttributeStatistic,
    pub priority_state: bool,
}

impl From<&AgilityRowView> for AgilityRowModel {
    fn from(view: &AgilityRowView) -> Self {
        let AgilityRowView {
            statistic,
            priority_state,
        } = view.clone();
        Self {
            statistic,
            priority_state,
        }
    }
}

impl Layer for AgilityRowModel {
    type Layer = PresentationLayer;
}

impl Model for AgilityRowModel {
    type View = AgilityRowView;
}
