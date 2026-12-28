use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDetailDialogIntroductionView {
    pub portrait_address: Option<String>,
    #[props(into)]
    pub description_text: String,
}

impl Layer for UnitDetailDialogIntroductionView {
    type Layer = PresentationLayer;
}

impl View for UnitDetailDialogIntroductionView {}
