use super::view::UnitDetailTriggerView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct UnitDetailTriggerModel {
    pub icon_address: Option<String>,
    pub unit_identity: ObjectIdentity,
}

impl From<&UnitDetailTriggerView> for UnitDetailTriggerModel {
    fn from(view: &UnitDetailTriggerView) -> Self {
        let UnitDetailTriggerView {
            icon_address,
            unit_identity,
        } = view.clone();
        Self {
            icon_address,
            unit_identity,
        }
    }
}

impl Layer for UnitDetailTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailTriggerModel {
    type View = UnitDetailTriggerView;
}
