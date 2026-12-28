mod model;
mod presentation;
mod view;

pub use view::PreviewGridView;
mod style;

use crate::components::app::components::shell::components::tile_face::TileFace;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PreviewGridModel;
use presentation::use_preview_grid;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PreviewGrid(props: PreviewGridView) -> Element {
    let model = PreviewGridModel::from(&props);
    let tiles = use_preview_grid(&model);
    rsx! {
        div {
            class: CLASS,
            for tile in tiles {
                TileFace {
                    coordinate: tile.coordinate,
                    icon: tile.icon,
                    label: tile.label,
                    hotkey: tile.hotkey,
                    badge_state: tile.badge_state,
                    state: tile.state,
                }
            }
        }
    }
}

assert_component!(PreviewGrid);
