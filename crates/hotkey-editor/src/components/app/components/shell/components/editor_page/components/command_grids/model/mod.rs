use super::view::CommandGridsView;
use dioxus::prelude::{EventHandler, Props, ScrollEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use std::rc::Rc;
use warcraft_api::WarcraftObjectId;
use warcraft_keybinds::GridSlotId;

#[derive(Props, Clone, PartialEq)]
pub struct CommandGridsModel {
    pub unit_id: WarcraftObjectId,
    pub command_card_slots: Rc<[GridSlotId]>,
    pub build_menu_slots: Option<Rc<[GridSlotId]>>,
    pub uprooted_menu_slots: Option<Rc<[GridSlotId]>>,
    pub research_menu_slots: Option<Rc<[GridSlotId]>>,
    #[props(default)]
    pub onscroll: Option<EventHandler<ScrollEvent>>,
}

impl From<&CommandGridsView> for CommandGridsModel {
    fn from(view: &CommandGridsView) -> Self {
        let CommandGridsView {
            unit_id,
            command_card_slots,
            build_menu_slots,
            uprooted_menu_slots,
            research_menu_slots,
        } = view.clone();
        Self {
            unit_id,
            command_card_slots,
            build_menu_slots,
            uprooted_menu_slots,
            research_menu_slots,
            onscroll: None,
        }
    }
}

impl Layer for CommandGridsModel {
    type Layer = PresentationLayer;
}

impl Model for CommandGridsModel {
    type View = CommandGridsView;
}
