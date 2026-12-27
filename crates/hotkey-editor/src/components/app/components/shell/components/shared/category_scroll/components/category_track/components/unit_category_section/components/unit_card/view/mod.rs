use crate::components::app::components::shell::components::shared::icons::IconUrl;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::{UnitKind, WarcraftObjectId};

#[derive(Clone, PartialEq)]
pub struct UnitCardView {
    pub unit_id: WarcraftObjectId,
    pub display_name: String,
    pub icon_path: Option<IconUrl>,
    pub unit_kind: UnitKind,
}

impl Layer for UnitCardView {
    type Layer = PresentationLayer;
}

impl View for UnitCardView {}
