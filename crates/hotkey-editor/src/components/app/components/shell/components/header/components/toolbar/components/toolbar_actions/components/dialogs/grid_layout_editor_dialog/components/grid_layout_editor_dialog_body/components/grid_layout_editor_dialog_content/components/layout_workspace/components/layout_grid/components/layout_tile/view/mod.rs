use super::state::LayoutTileState;
use dioxus::prelude::{DragData, Event, EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_keybinds::GridCoordinate;

#[derive(Clone, PartialEq)]
pub struct LayoutTileView {
    pub state: LayoutTileState,
    pub label: String,
    pub coordinate: GridCoordinate,
    pub ondragstart: EventHandler<Event<DragData>>,
    pub ondragend: EventHandler<Event<DragData>>,
    pub ondragover: EventHandler<Event<DragData>>,
    pub ondrop: EventHandler<Event<DragData>>,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for LayoutTileView {
    type Layer = PresentationLayer;
}

impl View for LayoutTileView {}
