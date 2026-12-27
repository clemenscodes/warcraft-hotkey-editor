pub mod components;
mod model;
mod presentation;
mod state;
mod view;

pub use state::GridTileState;
pub use view::GridTileView;

use components::empty_tile::EmptyTile;
use components::filled_tile::FilledTile;
use dioxus::prelude::{Element, component, rsx};
use model::GridTileModel;
use presentation::TileOccupancy;
use tw_macro::assert_component;

#[component]
pub fn GridTile(props: GridTileModel) -> Element {
    let GridTileModel {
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

assert_component!(GridTile);
