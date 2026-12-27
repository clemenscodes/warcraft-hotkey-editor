use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct MetadataLineView {
    pub name: String,
    pub unit_id: ObjectIdentity,
    pub count: usize,
}

impl Layer for MetadataLineView {
    type Layer = PresentationLayer;
}

impl View for MetadataLineView {}
