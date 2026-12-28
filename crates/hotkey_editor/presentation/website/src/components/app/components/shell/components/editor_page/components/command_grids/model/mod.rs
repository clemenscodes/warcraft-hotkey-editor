use super::view::CommandGridsView;
use dioxus::prelude::{EventHandler, ScrollEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct CommandGridsModel {
    pub unit_identity: ObjectIdentity,
    pub command_card_slots: Rc<[SlotIdentity]>,
    pub build_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub uprooted_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub research_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub scroll_handler: Option<EventHandler<ScrollEvent>>,
}

impl From<&CommandGridsView> for CommandGridsModel {
    fn from(view: &CommandGridsView) -> Self {
        let CommandGridsView {
            unit_identity,
            command_card_slots,
            build_menu_slots,
            uprooted_menu_slots,
            research_menu_slots,
            scroll_handler,
        } = view.clone();
        Self {
            unit_identity,
            command_card_slots,
            build_menu_slots,
            uprooted_menu_slots,
            research_menu_slots,
            scroll_handler,
        }
    }
}

impl Layer for CommandGridsModel {
    type Layer = PresentationLayer;
}

impl Model for CommandGridsModel {
    type View = CommandGridsView;
}
