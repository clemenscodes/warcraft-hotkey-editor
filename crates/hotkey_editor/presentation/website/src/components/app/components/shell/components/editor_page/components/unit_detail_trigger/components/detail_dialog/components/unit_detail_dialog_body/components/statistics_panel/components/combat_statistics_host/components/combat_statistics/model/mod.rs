use super::view::CombatStatisticsView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::attack::AttackStatistics;

#[derive(Clone, PartialEq)]
pub struct CombatStatisticsModel {
    pub attack: Option<AttackStatistics>,
}

impl From<&CombatStatisticsView> for CombatStatisticsModel {
    fn from(view: &CombatStatisticsView) -> Self {
        let CombatStatisticsView { attack } = view.clone();
        Self { attack }
    }
}

impl Layer for CombatStatisticsModel {
    type Layer = PresentationLayer;
}

impl Model for CombatStatisticsModel {
    type View = CombatStatisticsView;
}
