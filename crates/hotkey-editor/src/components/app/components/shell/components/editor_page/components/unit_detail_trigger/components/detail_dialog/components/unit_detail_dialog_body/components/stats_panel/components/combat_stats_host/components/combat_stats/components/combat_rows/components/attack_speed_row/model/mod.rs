use super::view::AttackSpeedRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::AttackSpeed;

#[derive(Props, Clone, PartialEq)]
pub struct AttackSpeedRowModel {
    pub value: AttackSpeed,
}

impl From<&AttackSpeedRowView> for AttackSpeedRowModel {
    fn from(view: &AttackSpeedRowView) -> Self {
        let AttackSpeedRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for AttackSpeedRowModel {
    type Layer = PresentationLayer;
}

impl Model for AttackSpeedRowModel {
    type View = AttackSpeedRowView;
}
