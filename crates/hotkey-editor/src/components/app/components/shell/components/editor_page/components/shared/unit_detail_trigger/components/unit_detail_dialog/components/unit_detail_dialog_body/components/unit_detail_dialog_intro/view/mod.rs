use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitDetailDialogIntroView {
    pub portrait_url: Option<String>,
    pub description_text: String,
}

impl Layer for UnitDetailDialogIntroView {
    type Layer = PresentationLayer;
}

impl View for UnitDetailDialogIntroView {}
