use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct CardSummaryView {
    pub display_name: String,
    pub unit_id: ObjectIdentity,
    pub selection_state: bool,
}

impl Layer for CardSummaryView {
    type Layer = PresentationLayer;
}

impl View for CardSummaryView {}
