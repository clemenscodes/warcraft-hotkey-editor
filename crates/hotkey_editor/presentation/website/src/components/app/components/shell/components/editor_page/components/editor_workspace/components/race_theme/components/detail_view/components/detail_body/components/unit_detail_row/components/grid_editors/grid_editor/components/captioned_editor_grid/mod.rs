pub mod components;
mod model;
mod view;

pub use view::CaptionedEditorGridView;
mod style;

use crate::components::app::components::shell::components::grid_heading::GridHeading;
use components::editor_grid::EditorGrid;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CaptionedEditorGridModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CaptionedEditorGrid(props: CaptionedEditorGridView) -> Element {
    let model = CaptionedEditorGridModel::from(&props);
    let heading = model.heading;
    let tiles = model.tiles;
    rsx! {
        div {
            class: CLASS,
            GridHeading {
                heading,
            }
            EditorGrid {
                tiles,
            }
        }
    }
}

assert_component!(CaptionedEditorGrid);
