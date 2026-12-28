use super::view::DamageRateRowView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::DamageRate;

#[derive(Clone, PartialEq)]
pub struct DamageRateRowModel {
    pub value: Option<DamageRate>,
}

impl From<&DamageRateRowView> for DamageRateRowModel {
    fn from(view: &DamageRateRowView) -> Self {
        let DamageRateRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for DamageRateRowModel {
    type Layer = PresentationLayer;
}

impl Model for DamageRateRowModel {
    type View = DamageRateRowView;
}
