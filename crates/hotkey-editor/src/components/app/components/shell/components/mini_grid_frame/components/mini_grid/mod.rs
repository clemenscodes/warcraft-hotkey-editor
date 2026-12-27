mod model;
mod view;

pub use view::MiniGridView;
mod style;

use crate::components::app::components::shell::components::board_tile::BoardTile;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MiniGridModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MiniGrid(props: MiniGridModel) -> Element {
    let tiles = props.tiles;
    rsx! {
        div {
            class: CLASS,
            for tile in tiles {
                BoardTile {
                    coordinate: tile.coordinate,
                    icon: tile.icon,
                    label: tile.label,
                    state: tile.state,
                    is_dragging_source: tile.is_dragging_source,
                    drag_hover: tile.drag_hover,
                }
            }
        }
    }
}

assert_component!(MiniGrid);
