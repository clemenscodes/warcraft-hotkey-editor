use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::HitPointsRegen;

#[derive(Clone, PartialEq)]
pub struct RegenConditionNoteView {
    pub regen: HitPointsRegen,
}

impl Layer for RegenConditionNoteView {
    type Layer = PresentationLayer;
}

impl View for RegenConditionNoteView {}
