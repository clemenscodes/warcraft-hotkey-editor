use super::view::SourceObjectIdentityView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;
#[derive(Clone, PartialEq)]
pub struct SourceObjectIdentityModel {
    pub unit_identity: ObjectIdentity,
}

impl From<&SourceObjectIdentityView> for SourceObjectIdentityModel {
    fn from(view: &SourceObjectIdentityView) -> Self {
        let SourceObjectIdentityView { unit_identity } = view.clone();
        Self { unit_identity }
    }
}

impl Layer for SourceObjectIdentityModel {
    type Layer = PresentationLayer;
}

impl Model for SourceObjectIdentityModel {
    type View = SourceObjectIdentityView;
}
