use super::view::StrengthRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::hero::AttributeStatistic;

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
