use super::view::RangeRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::attack::AttackRange;

#[derive(Clone, PartialEq)]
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
