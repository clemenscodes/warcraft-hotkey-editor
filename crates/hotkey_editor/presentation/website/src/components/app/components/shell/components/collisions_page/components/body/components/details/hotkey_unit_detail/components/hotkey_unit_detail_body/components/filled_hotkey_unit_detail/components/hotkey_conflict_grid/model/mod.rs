use super::view::HotkeyConflictGridView;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyConflictView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct HotkeyConflictGridModel {
    pub conflicts: Vec<HotkeyConflictView>,
    pub unit_identity: ObjectIdentity,
}

impl From<&HotkeyConflictGridView> for HotkeyConflictGridModel {
    fn from(view: &HotkeyConflictGridView) -> Self {
        let HotkeyConflictGridView {
            conflicts,
            unit_identity,
        } = view.clone();
        Self {
            conflicts,
            unit_identity,
        }
    }
}

impl Layer for HotkeyConflictGridModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyConflictGridModel {
    type View = HotkeyConflictGridView;
}
