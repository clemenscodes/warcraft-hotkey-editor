use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct PagerCardRaceThemeView {
    pub unit_id: WarcraftObjectId,
}

impl Layer for PagerCardRaceThemeView {
    type Layer = PresentationLayer;
}

impl View for PagerCardRaceThemeView {}
