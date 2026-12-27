use crate::components::app::components::shell::components::icons::IconUrl;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_unit::UnitKind;

#[derive(Clone, PartialEq)]
pub struct UnitCardView {
    pub unit_id: ObjectIdentity,
    pub display_name: String,
    pub icon_path: Option<IconUrl>,
    pub unit_kind: UnitKind,
}

impl Layer for UnitCardView {
    type Layer = PresentationLayer;
}

impl View for UnitCardView {}
