use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct HumanPagerCardThemeView {
    pub unit_id: ObjectIdentity,
}

impl Layer for HumanPagerCardThemeView {
    type Layer = PresentationLayer;
}

impl View for HumanPagerCardThemeView {}
