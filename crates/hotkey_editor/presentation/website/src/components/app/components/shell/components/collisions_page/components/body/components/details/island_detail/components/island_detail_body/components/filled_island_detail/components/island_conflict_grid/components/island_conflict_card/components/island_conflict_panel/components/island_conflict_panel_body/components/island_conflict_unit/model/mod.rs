use super::view::IslandConflictUnitView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct IslandConflictUnitModel {
    pub unit_identity: ObjectIdentity,
    pub icon_address: Option<String>,
    pub name: String,
}

impl From<&IslandConflictUnitView> for IslandConflictUnitModel {
    fn from(view: &IslandConflictUnitView) -> Self {
        let IslandConflictUnitView {
            unit_identity,
            icon_address,
            name,
        } = view.clone();
        Self {
            unit_identity,
            icon_address,
            name,
        }
    }
}

impl Layer for IslandConflictUnitModel {
    type Layer = PresentationLayer;
}

impl Model for IslandConflictUnitModel {
    type View = IslandConflictUnitView;
}
