use super::view::UnitDetailTriggerView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDetailTriggerModel {
    pub icon_url: Option<String>,
    pub unit_id: ObjectIdentity,
}

impl From<&UnitDetailTriggerView> for UnitDetailTriggerModel {
    fn from(view: &UnitDetailTriggerView) -> Self {
        let UnitDetailTriggerView { icon_url, unit_id } = view.clone();
        Self { icon_url, unit_id }
    }
}

impl Layer for UnitDetailTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailTriggerModel {
    type View = UnitDetailTriggerView;
}
