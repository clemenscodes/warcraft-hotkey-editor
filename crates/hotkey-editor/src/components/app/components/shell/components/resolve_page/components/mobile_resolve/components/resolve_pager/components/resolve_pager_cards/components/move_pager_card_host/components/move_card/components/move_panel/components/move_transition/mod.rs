pub mod components;
mod model;
mod view;

pub use view::MoveTransitionView;
mod style;

use components::move_arrow::MoveArrow;
use components::transition_column::TransitionColumn;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MoveTransitionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MoveTransition(props: MoveTransitionModel) -> Element {
    let from_placements = props.from_placements;
    let to_placements = props.to_placements;
    rsx! {
        div {
            class: CLASS,
            TransitionColumn {
                tooltip_positions: from_placements,
            }
            MoveArrow {}
            TransitionColumn {
                tooltip_positions: to_placements,
            }
        }
    }
}

assert_component!(MoveTransition);
