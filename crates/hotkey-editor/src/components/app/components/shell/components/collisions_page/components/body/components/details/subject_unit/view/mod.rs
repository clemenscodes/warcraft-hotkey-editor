use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct SubjectUnitView {
    pub unit_id: ObjectIdentity,
    pub icon_url: Option<String>,
    pub name: String,
}

impl Layer for SubjectUnitView {
    type Layer = PresentationLayer;
}

impl View for SubjectUnitView {}
