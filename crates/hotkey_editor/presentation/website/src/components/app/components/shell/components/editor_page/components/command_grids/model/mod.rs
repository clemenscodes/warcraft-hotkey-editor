use super::view::CommandGridsView;
use dioxus::prelude::{EventHandler, ScrollEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

#[derive(Clone, PartialEq)]
pub struct CommandGridsModel {
    pub unit_identity: ObjectIdentity,
    pub command_card_slots: Arc<[SlotIdentity]>,
    pub build_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub uprooted_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub research_menu_slots: Option<Arc<[SlotIdentity]>>,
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
