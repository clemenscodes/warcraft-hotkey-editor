use super::view::HotkeyConflictGridView;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyConflictView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyConflictGridModel {
    pub conflicts: Vec<HotkeyConflictView>,
    pub unit_id: ObjectIdentity,
}

impl From<&HotkeyConflictGridView> for HotkeyConflictGridModel {
    fn from(view: &HotkeyConflictGridView) -> Self {
        let HotkeyConflictGridView { conflicts, unit_id } = view.clone();
        Self { conflicts, unit_id }
    }
}

impl Layer for HotkeyConflictGridModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyConflictGridModel {
    type View = HotkeyConflictGridView;
}
