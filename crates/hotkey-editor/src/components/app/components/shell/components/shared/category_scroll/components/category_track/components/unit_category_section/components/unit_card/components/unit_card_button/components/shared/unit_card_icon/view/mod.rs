use crate::components::app::components::shell::components::shared::icons::IconUrl;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitCardIconView {
    pub icon_path: Option<IconUrl>,
    pub display_name: String,
}

impl Layer for UnitCardIconView {
    type Layer = PresentationLayer;
}

impl View for UnitCardIconView {}
