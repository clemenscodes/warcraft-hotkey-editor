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
pub fn TileFace(props: TileFaceView) -> Element {
    let model = TileFaceModel::from(&props);
    let coordinate = model.coordinate;
    let icon = model.icon.clone();
    let label = model.label.clone();
    let state = model.state;
    let drag_source_state = model.drag_source_state;
    let drag_hover = model.drag_hover;
    let letter = model.hotkey;
    let badge_state = model.badge_state;
    rsx! {
        div {
            class: CLASS,
            BoardTile {
                coordinate,
                icon,
                label,
                state,
                drag_source_state,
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
