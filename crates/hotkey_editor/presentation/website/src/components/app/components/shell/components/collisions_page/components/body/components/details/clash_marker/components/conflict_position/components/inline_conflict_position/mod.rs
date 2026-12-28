mod model;
mod view;

pub use view::InlineConflictPositionView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::mini_grid::MiniGrid;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InlineConflictPositionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InlineConflictPosition(props: InlineConflictPositionView) -> Element {
    let model = InlineConflictPositionModel::from(&props);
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

assert_component!(InlineConflictPosition);
