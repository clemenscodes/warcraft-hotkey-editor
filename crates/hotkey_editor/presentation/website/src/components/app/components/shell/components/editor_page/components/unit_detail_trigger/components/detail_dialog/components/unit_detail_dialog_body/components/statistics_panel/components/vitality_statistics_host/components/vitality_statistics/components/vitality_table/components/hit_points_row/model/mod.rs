use super::view::HitPointsRowView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::HitPointRegeneration;
use warcraft_core_statistics::HitPoints;

#[derive(Clone, PartialEq)]
pub struct HitPointsRowModel {
    pub value: HitPoints,
    pub regeneration: HitPointRegeneration,
}

impl From<&HitPointsRowView> for HitPointsRowModel {
    fn from(view: &HitPointsRowView) -> Self {
        let HitPointsRowView {
            value,
            regeneration,
        } = view.clone();
        Self {
            value,
            regeneration,
        }
    }
}

impl Layer for HitPointsRowModel {
    type Layer = PresentationLayer;
}

impl Model for HitPointsRowModel {
    type View = HitPointsRowView;
}
