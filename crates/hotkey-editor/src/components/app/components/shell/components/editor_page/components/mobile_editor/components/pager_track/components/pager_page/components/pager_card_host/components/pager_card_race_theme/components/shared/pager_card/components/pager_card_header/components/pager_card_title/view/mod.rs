use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct PagerCardTitleView {
    pub name: String,
    pub unit_id: WarcraftObjectId,
}

impl Layer for PagerCardTitleView {
    type Layer = PresentationLayer;
}

impl View for PagerCardTitleView {}
