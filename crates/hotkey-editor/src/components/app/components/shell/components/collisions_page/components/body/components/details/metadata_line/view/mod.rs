use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct MetadataLineView {
    pub name: String,
    pub unit_id: WarcraftObjectId,
    pub count: usize,
}

impl Layer for MetadataLineView {
    type Layer = PresentationLayer;
}

impl View for MetadataLineView {}
