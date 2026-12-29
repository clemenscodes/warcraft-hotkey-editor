use super::model::LayoutTileModel;
use crate::components::app::components::shell::components::editable_keycap::EditableKeycapState;
use dioxus::prelude::{DragData, Event, EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct LayoutTilePresentation {
    pub(super) label: String,
    pub(super) keycap_state: EditableKeycapState,
    pub(super) drag_start_handler: EventHandler<Event<DragData>>,
    pub(super) drag_end_handler: EventHandler<Event<DragData>>,
    pub(super) drag_movement_handler: EventHandler<Event<DragData>>,
    pub(super) drop_handler: EventHandler<Event<DragData>>,
    pub(super) click_handler: EventHandler<MouseEvent>,
}

impl From<&LayoutTileModel> for LayoutTilePresentation {
    fn from(props: &LayoutTileModel) -> Self {
        let label = props.label.clone();
        let keycap_state = EditableKeycapState::from(props.state);
        let drag_start_handler = props.drag_start_handler;
        let drag_end_handler = props.drag_end_handler;
        let drag_movement_handler = props.drag_movement_handler;
        let drop_handler = props.drop_handler;
        let click_handler = props.click_handler;
        Self {
            label,
            keycap_state,
            drag_start_handler,
            drag_end_handler,
            drag_movement_handler,
            drop_handler,
            click_handler,
        }
    }
}

impl Layer for LayoutTilePresentation {
    type Layer = PresentationLayer;
}

impl Presentation for LayoutTilePresentation {
    type Model = LayoutTileModel;
}
