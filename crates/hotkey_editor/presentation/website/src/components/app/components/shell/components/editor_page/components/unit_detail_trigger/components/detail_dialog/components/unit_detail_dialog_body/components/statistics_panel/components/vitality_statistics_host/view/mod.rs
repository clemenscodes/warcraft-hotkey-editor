use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::HitPoints;
use hotkey_editor_application::statistics::Mana;
use hotkey_editor_application::statistics::regeneration::HitPointRegeneration;
use hotkey_editor_application::statistics::regeneration::ManaRegeneration;

#[derive(Props, Clone, PartialEq)]
pub struct VitalityStatisticsHostView {
    pub hit_points: HitPoints,
    pub hit_points_regeneration: HitPointRegeneration,
    pub mana: Mana,
    pub mana_regeneration: ManaRegeneration,
}

impl Layer for VitalityStatisticsHostView {
    type Layer = PresentationLayer;
}

impl View for VitalityStatisticsHostView {}
