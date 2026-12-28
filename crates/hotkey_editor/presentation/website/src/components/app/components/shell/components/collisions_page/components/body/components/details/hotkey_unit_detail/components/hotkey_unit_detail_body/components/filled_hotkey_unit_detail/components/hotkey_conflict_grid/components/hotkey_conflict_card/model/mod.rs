use super::view::HotkeyConflictCardView;
use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyConflictView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct HotkeyConflictCardModel {
    pub conflict: HotkeyConflictView,
    pub unit_identity: ObjectIdentity,
}

impl From<&HotkeyConflictCardView> for HotkeyConflictCardModel {
    fn from(view: &HotkeyConflictCardView) -> Self {
        let HotkeyConflictCardView {
            conflict,
            unit_identity,
        } = view.clone();
        Self {
            conflict,
            unit_identity,
        }
    }
}

impl Layer for HotkeyConflictCardModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyConflictCardModel {
    type View = HotkeyConflictCardView;
}
