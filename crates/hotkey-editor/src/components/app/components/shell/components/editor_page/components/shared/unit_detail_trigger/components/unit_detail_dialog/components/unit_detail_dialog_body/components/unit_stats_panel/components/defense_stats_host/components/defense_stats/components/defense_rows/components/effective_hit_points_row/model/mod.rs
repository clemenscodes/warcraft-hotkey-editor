use super::view::EffectiveHitPointsRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::EffectiveHitPoints;

#[derive(Props, Clone, PartialEq)]
pub struct EffectiveHitPointsRowModel {
    pub value: EffectiveHitPoints,
}

impl From<&EffectiveHitPointsRowView> for EffectiveHitPointsRowModel {
    fn from(view: &EffectiveHitPointsRowView) -> Self {
        let EffectiveHitPointsRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for EffectiveHitPointsRowModel {
    type Layer = PresentationLayer;
}

impl Model for EffectiveHitPointsRowModel {
    type View = EffectiveHitPointsRowView;
}
