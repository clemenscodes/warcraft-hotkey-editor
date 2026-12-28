use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::HitPointRegeneration;

#[derive(Props, Clone, PartialEq)]
pub struct RegenerationConditionNoteView {
    pub regeneration: HitPointRegeneration,
}

impl Layer for RegenerationConditionNoteView {
    type Layer = PresentationLayer;
}

impl View for RegenerationConditionNoteView {}
