use super::view::IntelligenceRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::hero::AttributeStatistic;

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
