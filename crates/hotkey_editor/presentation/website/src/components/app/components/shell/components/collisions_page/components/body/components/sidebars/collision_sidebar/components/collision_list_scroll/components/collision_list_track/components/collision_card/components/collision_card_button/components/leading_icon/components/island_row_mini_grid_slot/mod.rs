mod model;
mod view;

pub use view::IslandRowMiniGridSlotView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::mini_grid::MiniGrid;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IslandRowMiniGridSlotModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IslandRowMiniGridSlot(props: IslandRowMiniGridSlotView) -> Element {
    let model = IslandRowMiniGridSlotModel::from(&props);
    let coordinate = model.coordinate;
    rsx! {
        div {
            class: CLASS,
            MiniGrid {
                coordinate,
            }
        }
    }
}

assert_component!(IslandRowMiniGridSlot);
