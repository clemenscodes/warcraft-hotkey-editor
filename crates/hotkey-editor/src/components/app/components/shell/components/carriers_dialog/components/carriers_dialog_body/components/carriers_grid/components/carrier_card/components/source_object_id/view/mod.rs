use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct SourceObjectIdView {
    pub unit_id: WarcraftObjectId,
}

impl Layer for SourceObjectIdView {
    type Layer = PresentationLayer;
}

impl View for SourceObjectIdView {}
