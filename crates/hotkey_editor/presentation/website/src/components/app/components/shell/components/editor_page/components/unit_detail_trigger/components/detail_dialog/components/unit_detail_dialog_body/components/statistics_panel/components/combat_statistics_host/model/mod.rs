use super::view::CombatStatisticsHostView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::AttackStatistics;

#[derive(Clone, PartialEq)]
pub struct CombatStatisticsHostModel {
    pub attack: Option<AttackStatistics>,
}

impl From<&CombatStatisticsHostView> for CombatStatisticsHostModel {
    fn from(view: &CombatStatisticsHostView) -> Self {
        let CombatStatisticsHostView { attack } = view.clone();
        Self { attack }
    }
}

impl Layer for CombatStatisticsHostModel {
    type Layer = PresentationLayer;
}

impl Model for CombatStatisticsHostModel {
    type View = CombatStatisticsHostView;
}
