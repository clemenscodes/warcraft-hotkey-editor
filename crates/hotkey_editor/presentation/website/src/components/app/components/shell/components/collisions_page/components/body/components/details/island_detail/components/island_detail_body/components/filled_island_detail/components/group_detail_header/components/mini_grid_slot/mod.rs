mod model;
mod view;

mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::mini_grid::MiniGrid;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MiniGridSlotModel;
use view::MiniGridSlotView;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MiniGridSlot(props: MiniGridSlotView) -> Element {
    let model = MiniGridSlotModel::from(&props);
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

assert_component!(MiniGridSlot);
