use crate::components::app::components::shell::components::icons::IconUrl;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct UnitCardButtonView {
    pub icon_path: Option<IconUrl>,
    pub display_name: String,
    pub unit_id: WarcraftObjectId,
    pub selection_state: bool,
    pub onclick: EventHandler<MouseEvent>,
    pub onkeydown: EventHandler<KeyboardEvent>,
}

impl Layer for UnitCardButtonView {
    type Layer = PresentationLayer;
}

impl View for UnitCardButtonView {}
