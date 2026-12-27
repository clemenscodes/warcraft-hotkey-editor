use super::view::HitPointsRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::HitPointRegeneration;
use warcraft_core_statistics::HitPoints;

#[derive(Props, Clone, PartialEq)]
pub struct HitPointsRowModel {
    pub value: HitPoints,
    pub regen: HitPointRegeneration,
}

impl From<&HitPointsRowView> for HitPointsRowModel {
    fn from(view: &HitPointsRowView) -> Self {
        let HitPointsRowView { value, regen } = view.clone();
        Self { value, regen }
    }
}

impl Layer for HitPointsRowModel {
    type Layer = PresentationLayer;
}

impl Model for HitPointsRowModel {
    type View = HitPointsRowView;
}
