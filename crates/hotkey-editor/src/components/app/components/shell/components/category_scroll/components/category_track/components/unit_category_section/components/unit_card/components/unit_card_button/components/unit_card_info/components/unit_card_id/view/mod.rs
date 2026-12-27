use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct UnitCardIdView {
    pub unit_id: WarcraftObjectId,
    pub selection_state: bool,
}

impl Layer for UnitCardIdView {
    type Layer = PresentationLayer;
}

impl View for UnitCardIdView {}
