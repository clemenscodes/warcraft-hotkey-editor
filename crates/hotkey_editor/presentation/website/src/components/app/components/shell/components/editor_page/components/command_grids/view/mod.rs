use dioxus::prelude::{EventHandler, Props, ScrollEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct CommandGridsView {
    pub unit_identity: ObjectIdentity,
    pub command_card_slots: Rc<[SlotIdentity]>,
    pub build_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub uprooted_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub research_menu_slots: Option<Rc<[SlotIdentity]>>,
    #[props(default)]
    pub scroll_handler: Option<EventHandler<ScrollEvent>>,
}

impl Layer for CommandGridsView {
    type Layer = PresentationLayer;
}

impl View for CommandGridsView {}
