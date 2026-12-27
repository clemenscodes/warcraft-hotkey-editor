use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct FightNameButtonView {
    pub name: String,
    pub object_id: ObjectIdentity,
    pub has_unit: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for FightNameButtonView {
    type Layer = PresentationLayer;
}

impl View for FightNameButtonView {}
