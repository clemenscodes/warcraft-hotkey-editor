use super::view::SelectedUnitCardIdentityView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct SelectedUnitCardIdentityModel {
    pub unit_identity: ObjectIdentity,
}

impl From<&SelectedUnitCardIdentityView> for SelectedUnitCardIdentityModel {
    fn from(view: &SelectedUnitCardIdentityView) -> Self {
        let SelectedUnitCardIdentityView { unit_identity } = view.clone();
        Self { unit_identity }
    }
}

impl Layer for SelectedUnitCardIdentityModel {
    type Layer = PresentationLayer;
}

impl Model for SelectedUnitCardIdentityModel {
    type View = SelectedUnitCardIdentityView;
}
