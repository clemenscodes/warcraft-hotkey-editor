use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitDetailDialogPortraitSlotView {
    pub portrait_url: Option<String>,
}

impl Layer for UnitDetailDialogPortraitSlotView {
    type Layer = PresentationLayer;
}

impl View for UnitDetailDialogPortraitSlotView {}
