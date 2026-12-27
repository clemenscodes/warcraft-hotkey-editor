use super::view::HitPointsRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::{HitPoints, HitPointsRegen};

#[derive(Props, Clone, PartialEq)]
pub struct HitPointsRowModel {
    pub value: HitPoints,
    pub regen: HitPointsRegen,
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
