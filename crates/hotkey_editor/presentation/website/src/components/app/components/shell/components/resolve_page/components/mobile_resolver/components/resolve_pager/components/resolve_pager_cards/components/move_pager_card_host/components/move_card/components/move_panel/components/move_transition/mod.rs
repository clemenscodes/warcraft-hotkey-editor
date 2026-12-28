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
pub fn MoveTransition(props: MoveTransitionView) -> Element {
    let model = MoveTransitionModel::from(&props);
    let origin_positions = model.origin_positions;
    let target_positions = model.target_positions;
    rsx! {
        div {
            class: CLASS,
            TransitionColumn {
                tooltip_positions: origin_positions,
            }
            MoveArrow {}
            TransitionColumn {
                tooltip_positions: target_positions,
            }
        }
    }
}

assert_component!(MoveTransition);
