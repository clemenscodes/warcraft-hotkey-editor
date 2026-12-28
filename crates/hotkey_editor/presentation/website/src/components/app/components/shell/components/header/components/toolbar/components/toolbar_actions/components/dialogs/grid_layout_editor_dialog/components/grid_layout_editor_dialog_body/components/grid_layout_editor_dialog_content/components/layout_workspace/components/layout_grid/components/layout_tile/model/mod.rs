use super::state::LayoutTileState;
use super::view::LayoutTileView;
use dioxus::prelude::{DragData, Event, EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_grid::Coordinate;

#[derive(Clone, PartialEq)]
pub struct LayoutTileModel {
    pub state: LayoutTileState,
    pub label: String,
    pub coordinate: Coordinate,
    pub drag_start_handler: EventHandler<Event<DragData>>,
    pub drag_end_handler: EventHandler<Event<DragData>>,
    pub drag_movement_handler: EventHandler<Event<DragData>>,
    pub drop_handler: EventHandler<Event<DragData>>,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&LayoutTileView> for LayoutTileModel {
    fn from(view: &LayoutTileView) -> Self {
        let LayoutTileView {
            state,
            label,
            coordinate,
            drag_start_handler,
            drag_end_handler,
            drag_movement_handler,
            drop_handler,
            click_handler,
        } = view.clone();
        Self {
            state,
            label,
            coordinate,
            drag_start_handler,
            drag_end_handler,
            drag_movement_handler,
            drop_handler,
            click_handler,
        }
    }
}

impl Layer for LayoutTileModel {
    type Layer = PresentationLayer;
}

impl Model for LayoutTileModel {
    type View = LayoutTileView;
}
