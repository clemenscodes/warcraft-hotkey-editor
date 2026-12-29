use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::combat::DefenseType;
use hotkey_editor_application::statistics::ArmorFigure;
use hotkey_editor_application::statistics::EffectiveHitPoints;
use hotkey_editor_application::statistics::Evasion;

#[derive(Props, Clone, PartialEq)]
pub struct DefenseRowsView {
    pub armor: ArmorFigure,
    pub defense_type: DefenseType,
    pub effective_hit_points: EffectiveHitPoints,
    pub evasion: Evasion,
}

impl Layer for DefenseRowsView {
    type Layer = PresentationLayer;
}

impl View for DefenseRowsView {}
