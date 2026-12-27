use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::HitPointRegeneration;
use warcraft_core_statistics::HitPoints;

#[derive(Clone, PartialEq)]
pub struct HitPointsRowView {
    pub value: HitPoints,
    pub regen: HitPointRegeneration,
}

impl Layer for HitPointsRowView {
    type Layer = PresentationLayer;
}

impl View for HitPointsRowView {}
