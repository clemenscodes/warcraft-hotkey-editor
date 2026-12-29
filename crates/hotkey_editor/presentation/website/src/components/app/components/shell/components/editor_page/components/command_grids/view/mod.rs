use dioxus::prelude::{EventHandler, Props, ScrollEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

#[derive(Props, Clone, PartialEq)]
pub struct CommandGridsView {
    pub unit_identity: ObjectIdentity,
    pub command_card_slots: Arc<[SlotIdentity]>,
    pub build_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub uprooted_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub research_menu_slots: Option<Arc<[SlotIdentity]>>,
    #[props(default)]
    pub scroll_handler: Option<EventHandler<ScrollEvent>>,
}

impl Layer for CommandGridsView {
    type Layer = PresentationLayer;
}

impl View for CommandGridsView {}
