pub mod components;
mod model;
mod style;
mod view;

pub use view::TileFaceView;

use crate::components::app::components::shell::components::board_tile::BoardTile;
use components::tile_badge::TileBadge;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TileFaceModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TileFace(props: TileFaceModel) -> Element {
    let coordinate = props.coordinate;
    let icon = props.icon.clone();
    let label = props.label.clone();
    let state = props.state;
    let is_dragging_source = props.is_dragging_source;
    let drag_hover = props.drag_hover;
    let letter = props.hotkey;
    let badge_state = props.badge_state;
    rsx! {
        div {
            class: CLASS,
            BoardTile {
                coordinate,
                icon,
                label,
                state,
                is_dragging_source,
                drag_hover,
            }
            TileBadge {
                letter,
                state: badge_state,
            }
        }
    }
}

assert_component!(TileFace);
