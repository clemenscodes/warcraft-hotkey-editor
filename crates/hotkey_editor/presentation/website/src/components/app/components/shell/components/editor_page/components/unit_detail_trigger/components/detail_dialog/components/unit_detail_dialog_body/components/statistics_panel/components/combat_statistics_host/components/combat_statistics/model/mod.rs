use super::view::CombatStatisticsView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::AttackStatistics;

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
