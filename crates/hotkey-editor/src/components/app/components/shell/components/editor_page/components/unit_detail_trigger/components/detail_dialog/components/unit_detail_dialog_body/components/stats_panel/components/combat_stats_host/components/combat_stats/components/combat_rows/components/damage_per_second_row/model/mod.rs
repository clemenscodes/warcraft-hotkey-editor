use super::view::DamagePerSecondRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::DamageRate;

#[derive(Props, Clone, PartialEq)]
pub struct DamagePerSecondRowModel {
    pub value: Option<DamageRate>,
}

impl From<&DamagePerSecondRowView> for DamagePerSecondRowModel {
    fn from(view: &DamagePerSecondRowView) -> Self {
        let DamagePerSecondRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for DamagePerSecondRowModel {
    type Layer = PresentationLayer;
}

impl Model for DamagePerSecondRowModel {
    type View = DamagePerSecondRowView;
}
