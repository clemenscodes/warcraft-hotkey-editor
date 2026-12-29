use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDetailDialogPortraitSlotView {
    pub portrait_address: Option<String>,
}

impl Layer for UnitDetailDialogPortraitSlotView {
    type Layer = PresentationLayer;
}

impl View for UnitDetailDialogPortraitSlotView {}
