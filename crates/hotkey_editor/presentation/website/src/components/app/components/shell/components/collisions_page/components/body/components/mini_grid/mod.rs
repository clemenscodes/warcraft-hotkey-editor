mod model;
mod presentation;
mod view;

pub use view::MiniGridView;
mod style;

use crate::components::app::components::shell::components::mini_grid_frame::MiniGridFrame;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MiniGridModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MiniGrid(props: MiniGridView) -> Element {
    let model = MiniGridModel::from(&props);
    let tiles = presentation::grid(&model);
    rsx! {
        div {
            class: CLASS,
            MiniGridFrame {
                tiles,
            }
        }
    }
}

assert_component!(MiniGrid);
