use super::view::HitPointsValueView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::HitPoints;

#[derive(Props, Clone, PartialEq)]
pub struct HitPointsValueModel {
    pub value: HitPoints,
}

impl From<&HitPointsValueView> for HitPointsValueModel {
    fn from(view: &HitPointsValueView) -> Self {
        let HitPointsValueView { value } = view.clone();
        Self { value }
    }
}

impl Layer for HitPointsValueModel {
    type Layer = PresentationLayer;
}

impl Model for HitPointsValueModel {
    type View = HitPointsValueView;
}
