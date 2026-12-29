use super::view::PrimaryAttributeRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::Gain;
use hotkey_editor_application::statistics::hero::AttributeStatistic;

#[derive(Clone, PartialEq)]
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
