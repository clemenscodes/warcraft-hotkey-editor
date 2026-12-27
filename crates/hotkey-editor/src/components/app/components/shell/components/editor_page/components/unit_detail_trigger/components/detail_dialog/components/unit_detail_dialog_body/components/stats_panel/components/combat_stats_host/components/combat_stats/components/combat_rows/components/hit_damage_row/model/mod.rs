use super::view::HitDamageRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::DamageRange;

#[derive(Props, Clone, PartialEq)]
pub struct HitDamageRowModel {
    pub value: DamageRange,
}

impl From<&HitDamageRowView> for HitDamageRowModel {
    fn from(view: &HitDamageRowView) -> Self {
        let HitDamageRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for HitDamageRowModel {
    type Layer = PresentationLayer;
}

impl Model for HitDamageRowModel {
    type View = HitDamageRowView;
}
