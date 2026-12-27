use super::state::GridTileState;
use super::view::GridTileView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::{ColumnIndex, GridCoordinate, RowIndex};

#[derive(Props, Clone, PartialEq)]
pub struct GridTileModel {
    #[props(default = GridCoordinate::new(ColumnIndex::Zero, RowIndex::Zero))]
    pub coordinate: GridCoordinate,
    #[props(default)]
    pub icon: Option<String>,
    #[props(default)]
    pub label: String,
    #[props(default)]
    pub state: GridTileState,
    #[props(default)]
    pub is_dragging_source: bool,
    #[props(default)]
    pub is_drag_over: bool,
}

impl From<&GridTileView> for GridTileModel {
    fn from(view: &GridTileView) -> Self {
        let coordinate = view.coordinate;
        let icon = view.icon.clone();
        let label = view.label.clone();
        let state = view.state;
        let is_dragging_source = view.is_dragging_source;
        let is_drag_over = view.is_drag_over;
        Self {
            coordinate,
            icon,
            label,
            state,
            is_dragging_source,
            is_drag_over,
        }
    }
}

impl Layer for GridTileModel {
    type Layer = PresentationLayer;
}

impl Model for GridTileModel {
    type View = GridTileView;
}
