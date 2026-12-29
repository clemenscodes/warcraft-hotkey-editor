use super::view::StatisticsPanelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct StatisticsPanelModel {
    pub unit_identity: ObjectIdentity,
    pub has_hero_attributes: bool,
}

impl From<&StatisticsPanelView> for StatisticsPanelModel {
    fn from(view: &StatisticsPanelView) -> Self {
        let StatisticsPanelView {
            unit_identity,
            has_hero_attributes,
        } = view.clone();
        Self {
            unit_identity,
            has_hero_attributes,
        }
    }
}

impl Layer for StatisticsPanelModel {
    type Layer = PresentationLayer;
}

impl Model for StatisticsPanelModel {
    type View = StatisticsPanelView;
}
