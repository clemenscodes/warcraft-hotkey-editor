pub mod components;
mod model;
mod presentation;
mod state;
mod view;

pub use state::GridTileState;
pub use view::BoardTileView;

use components::empty_tile::EmptyTile;
use components::filled_tile::FilledTile;
use dioxus::prelude::{Element, component, rsx};
use model::BoardTileModel;
use presentation::TileOccupancy;
use tw_macro::assert_component;

#[component]
pub fn BoardTile(props: BoardTileModel) -> Element {
    let BoardTileModel {
        coordinate: _,
        icon,
        label,
        state,
        is_dragging_source,
        drag_hover,
    } = props;
    let occupancy = TileOccupancy::from(state);
    match occupancy {
        TileOccupancy::Filled => rsx! {
            FilledTile {
                state,
                icon,
                label,
                is_dragging_source,
                drag_hover,
            }
        },
        TileOccupancy::Empty => rsx! {
            EmptyTile { state, drag_hover }
        },
    }
}

assert_component!(BoardTile);
