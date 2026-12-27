use super::view::RangeRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::AttackRange;

#[derive(Props, Clone, PartialEq)]
pub struct RangeRowModel {
    pub value: AttackRange,
}

impl From<&RangeRowView> for RangeRowModel {
    fn from(view: &RangeRowView) -> Self {
        let RangeRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for RangeRowModel {
    type Layer = PresentationLayer;
}

impl Model for RangeRowModel {
    type View = RangeRowView;
}
