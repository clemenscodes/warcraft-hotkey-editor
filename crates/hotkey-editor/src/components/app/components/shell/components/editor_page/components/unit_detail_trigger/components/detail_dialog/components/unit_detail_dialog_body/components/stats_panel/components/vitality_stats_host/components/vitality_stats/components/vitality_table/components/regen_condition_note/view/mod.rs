use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::HitPointRegeneration;

#[derive(Clone, PartialEq)]
pub struct RegenConditionNoteView {
    pub regen: HitPointRegeneration,
}

impl Layer for RegenConditionNoteView {
    type Layer = PresentationLayer;
}

impl View for RegenConditionNoteView {}
