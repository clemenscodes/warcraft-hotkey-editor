use super::view::SelectedUnitCardIdView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct SelectedUnitCardIdModel {
    pub unit_id: ObjectIdentity,
}

impl From<&SelectedUnitCardIdView> for SelectedUnitCardIdModel {
    fn from(view: &SelectedUnitCardIdView) -> Self {
        let SelectedUnitCardIdView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for SelectedUnitCardIdModel {
    type Layer = PresentationLayer;
}

impl Model for SelectedUnitCardIdModel {
    type View = SelectedUnitCardIdView;
}
