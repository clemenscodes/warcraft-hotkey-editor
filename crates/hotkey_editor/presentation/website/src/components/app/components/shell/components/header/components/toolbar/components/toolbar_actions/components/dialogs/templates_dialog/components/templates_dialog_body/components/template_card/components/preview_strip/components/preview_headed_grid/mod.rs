pub mod components;
mod model;
mod view;

pub use view::PreviewHeadedGridView;
mod style;

use components::heading_line::HeadingLine;
use components::preview_grid::PreviewGrid;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PreviewHeadedGridModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PreviewHeadedGrid(props: PreviewHeadedGridView) -> Element {
    let model = PreviewHeadedGridModel::from(&props);
    let heading = model.heading;
    let tiles = model.tiles;
    rsx! {
        div {
            class: CLASS,
            HeadingLine {
                heading,
            }
            PreviewGrid {
                tiles,
            }
        }
    }
}

assert_component!(PreviewHeadedGrid);
