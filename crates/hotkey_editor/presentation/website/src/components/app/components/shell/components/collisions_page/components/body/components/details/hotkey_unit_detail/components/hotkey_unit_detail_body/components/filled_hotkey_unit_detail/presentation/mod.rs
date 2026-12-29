use super::model::FilledHotkeyUnitDetailModel;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyConflictView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_application::identity::ObjectIdentity;

pub struct FilledHotkeyUnitDetailPresentation {
    pub(super) unit: UnitIconView,
    pub(super) count: usize,
    pub(super) unit_identity: ObjectIdentity,
    pub(super) conflicts: Vec<HotkeyConflictView>,
}

impl From<&FilledHotkeyUnitDetailModel> for FilledHotkeyUnitDetailPresentation {
    fn from(model: &FilledHotkeyUnitDetailModel) -> Self {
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

impl Layer for FilledHotkeyUnitDetailPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for FilledHotkeyUnitDetailPresentation {
    type Model = FilledHotkeyUnitDetailModel;
}
