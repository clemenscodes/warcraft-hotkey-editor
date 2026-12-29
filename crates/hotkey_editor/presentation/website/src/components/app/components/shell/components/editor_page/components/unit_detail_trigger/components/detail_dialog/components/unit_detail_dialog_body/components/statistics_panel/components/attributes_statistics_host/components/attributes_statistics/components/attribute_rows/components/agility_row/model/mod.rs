use super::view::AgilityRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::hero::AttributeStatistic;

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
