use super::view::UnitDetailDialogPortraitSlotView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UnitDetailDialogPortraitSlotModel {
    pub portrait_address: Option<String>,
}

impl From<&UnitDetailDialogPortraitSlotView> for UnitDetailDialogPortraitSlotModel {
    fn from(view: &UnitDetailDialogPortraitSlotView) -> Self {
        let UnitDetailDialogPortraitSlotView { portrait_address } = view.clone();
        Self { portrait_address }
    }
}

impl Layer for UnitDetailDialogPortraitSlotModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailDialogPortraitSlotModel {
    type View = UnitDetailDialogPortraitSlotView;
}
