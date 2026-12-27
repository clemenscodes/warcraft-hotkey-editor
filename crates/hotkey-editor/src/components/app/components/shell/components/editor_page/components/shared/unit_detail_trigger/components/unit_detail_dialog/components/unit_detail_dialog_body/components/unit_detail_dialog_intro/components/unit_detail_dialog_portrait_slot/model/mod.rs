use super::view::UnitDetailDialogPortraitSlotView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDetailDialogPortraitSlotModel {
    pub portrait_url: Option<String>,
}

impl From<&UnitDetailDialogPortraitSlotView> for UnitDetailDialogPortraitSlotModel {
    fn from(view: &UnitDetailDialogPortraitSlotView) -> Self {
        let UnitDetailDialogPortraitSlotView { portrait_url } = view.clone();
        Self { portrait_url }
    }
}

impl Layer for UnitDetailDialogPortraitSlotModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailDialogPortraitSlotModel {
    type View = UnitDetailDialogPortraitSlotView;
}
