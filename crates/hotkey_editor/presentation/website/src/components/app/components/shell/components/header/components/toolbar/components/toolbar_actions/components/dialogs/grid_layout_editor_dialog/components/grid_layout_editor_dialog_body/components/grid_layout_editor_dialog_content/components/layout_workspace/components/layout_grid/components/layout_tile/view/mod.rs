use super::state::LayoutTileState;
use dioxus::prelude::{DragData, Event, EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_grid::Coordinate;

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
