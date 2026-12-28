mod model;
mod view;

pub use view::TopConflictPositionView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::mini_grid::MiniGrid;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TopConflictPositionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TopConflictPosition(props: TopConflictPositionView) -> Element {
    let model = TopConflictPositionModel::from(&props);
    let coordinate = model.coordinate;
    rsx! {
        span {
            class: CLASS,
            MiniGrid {
                coordinate,
            }
        }
    }
}

assert_component!(TopConflictPosition);
