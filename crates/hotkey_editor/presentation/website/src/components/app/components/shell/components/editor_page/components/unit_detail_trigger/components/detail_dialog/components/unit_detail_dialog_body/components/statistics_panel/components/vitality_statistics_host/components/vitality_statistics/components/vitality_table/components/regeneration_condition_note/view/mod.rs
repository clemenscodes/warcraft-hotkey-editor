use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::regeneration::HitPointRegeneration;

#[derive(Props, Clone, PartialEq)]
pub struct RegenerationConditionNoteView {
    pub regeneration: HitPointRegeneration,
}

impl Layer for RegenerationConditionNoteView {
    type Layer = PresentationLayer;
}

impl View for RegenerationConditionNoteView {}
