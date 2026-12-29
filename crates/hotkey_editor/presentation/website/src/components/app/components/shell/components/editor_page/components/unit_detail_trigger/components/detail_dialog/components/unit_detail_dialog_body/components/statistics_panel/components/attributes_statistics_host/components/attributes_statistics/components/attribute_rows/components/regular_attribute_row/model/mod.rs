use super::view::RegularAttributeRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::Gain;
use hotkey_editor_application::statistics::hero::AttributeStatistic;

#[derive(Clone, PartialEq)]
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
