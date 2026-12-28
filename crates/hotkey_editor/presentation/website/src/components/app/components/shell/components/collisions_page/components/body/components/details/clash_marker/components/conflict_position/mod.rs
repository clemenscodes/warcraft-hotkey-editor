pub mod components;
mod model;
mod view;

pub use view::ConflictPositionView;

use components::inline_conflict_position::InlineConflictPosition;
use components::top_conflict_position::TopConflictPosition;
use dioxus::prelude::{Element, component, rsx};
use model::ConflictPositionModel;
use tw_macro::assert_component;

#[component]
pub fn ConflictPosition(props: ConflictPositionView) -> Element {
    let model = ConflictPositionModel::from(&props);
    let coordinate = model.coordinate;
    match model.top_row_state {
        true => rsx! {
            TopConflictPosition {
                coordinate,
            }
        },
        false => rsx! {
            InlineConflictPosition {
                coordinate,
            }
        },
    }
}

assert_component!(ConflictPosition);
