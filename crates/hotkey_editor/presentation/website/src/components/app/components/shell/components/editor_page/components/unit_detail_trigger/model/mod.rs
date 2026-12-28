use super::view::UnitDetailTriggerView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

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
