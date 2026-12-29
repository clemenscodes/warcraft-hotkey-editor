use super::state::LayoutTileState;
use dioxus::prelude::{DragData, Event, EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::coordinate::Coordinate;

#[derive(Props, Clone, PartialEq)]
pub struct LayoutTileView {
    pub state: LayoutTileState,
    pub label: String,
    pub coordinate: Coordinate,
    pub drag_start_handler: EventHandler<Event<DragData>>,
    pub drag_end_handler: EventHandler<Event<DragData>>,
    pub drag_movement_handler: EventHandler<Event<DragData>>,
    pub drop_handler: EventHandler<Event<DragData>>,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for LayoutTileView {
    type Layer = PresentationLayer;
}

impl View for LayoutTileView {}
