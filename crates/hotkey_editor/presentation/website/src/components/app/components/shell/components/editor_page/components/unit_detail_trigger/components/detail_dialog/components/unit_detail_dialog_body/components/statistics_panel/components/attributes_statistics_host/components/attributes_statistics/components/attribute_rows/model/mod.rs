use super::view::AttributeRowsView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::hero::AttributeStatistic;

#[derive(Clone, PartialEq)]
pub struct AttributeRowsModel {
    pub strength: AttributeStatistic,
    pub strength_priority: bool,
    pub agility: AttributeStatistic,
    pub agility_priority: bool,
    pub intelligence: AttributeStatistic,
    pub intelligence_priority: bool,
}

impl From<&AttributeRowsView> for AttributeRowsModel {
    fn from(view: &AttributeRowsView) -> Self {
        let AttributeRowsView {
            strength,
            strength_priority,
            agility,
            agility_priority,
            intelligence,
            intelligence_priority,
        } = view.clone();
        Self {
            strength,
            strength_priority,
            agility,
            agility_priority,
            intelligence,
            intelligence_priority,
        }
    }
}

impl Layer for AttributeRowsModel {
    type Layer = PresentationLayer;
}

impl Model for AttributeRowsModel {
    type View = AttributeRowsView;
}
