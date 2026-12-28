pub mod components;
mod model;
mod view;

pub use view::MiniGridFrameView;
mod style;

use components::mini_grid::MiniGrid;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MiniGridFrameModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MiniGridFrame(props: MiniGridFrameView) -> Element {
    let model = MiniGridFrameModel::from(&props);
    let tiles = model.tiles;
    rsx! {
        div {
            class: CLASS,
            MiniGrid {
                tiles,
            }
        }
    }
}

assert_component!(MiniGridFrame);
