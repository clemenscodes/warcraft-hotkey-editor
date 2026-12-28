pub mod components;
mod model;
mod view;

pub use view::CarouselDotsView;
mod style;

use components::carousel_dot::CarouselDot;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CarouselDotsModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CarouselDots(props: CarouselDotsView) -> Element {
    let model = CarouselDotsModel::from(&props);
    let grid_count = model.grid_count;
    let active_grid_index = model.active_grid_index;
    if grid_count <= 1 {
        return rsx! {};
    }
    rsx! {
        div {
            class: CLASS,
            for grid_index in 0..grid_count {
                CarouselDot {
                    key: "{grid_index}",
                    activity: grid_index == active_grid_index,
                }
            }
        }
    }
}

assert_component!(CarouselDots);
