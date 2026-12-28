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
pub fn BoardTile(props: BoardTileView) -> Element {
    let model = BoardTileModel::from(&props);
    let BoardTileModel {
        coordinate: _,
        icon,
        label,
        state,
        drag_source_state,
        drag_hover,
    } = model;
    let occupancy = TileOccupancy::from(state);
    match occupancy {
        TileOccupancy::Occupancy => rsx! {
            FilledTile {
                state,
                icon,
                label,
                drag_source_state,
                drag_hover,
            }
        },
        TileOccupancy::Vacancy => rsx! {
            EmptyTile { state, drag_hover }
        },
    }
}

assert_component!(BoardTile);
