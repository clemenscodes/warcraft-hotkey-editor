use crate::components::app::components::shell::components::icons::IconUrl;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitPortraitIconView {
    pub icon_path: Option<IconUrl>,
    pub display_name: String,
}

impl Layer for UnitPortraitIconView {
    type Layer = PresentationLayer;
}

impl View for UnitPortraitIconView {}
