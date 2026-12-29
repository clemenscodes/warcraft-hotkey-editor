use super::model::FilledUnitPositionDetailModel;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitIconView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionConflictView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_application::identity::ObjectIdentity;

pub struct FilledUnitPositionDetailPresentation {
    pub(super) unit: UnitIconView,
    pub(super) count: usize,
    pub(super) unit_identity: ObjectIdentity,
    pub(super) conflicts: Vec<UnitPositionConflictView>,
}

impl From<&FilledUnitPositionDetailModel> for FilledUnitPositionDetailPresentation {
    fn from(model: &FilledUnitPositionDetailModel) -> Self {
        let unit_view = &model.unit_view;
        let unit = unit_view.unit().clone();
        let count = unit_view.collision_count();
        let unit_identity = unit.unit_identity();
        let conflicts = unit_view.conflicts().to_vec();
        Self {
            unit,
            count,
            unit_identity,
            conflicts,
        }
    }
}

impl Layer for FilledUnitPositionDetailPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for FilledUnitPositionDetailPresentation {
    type Model = FilledUnitPositionDetailModel;
}
