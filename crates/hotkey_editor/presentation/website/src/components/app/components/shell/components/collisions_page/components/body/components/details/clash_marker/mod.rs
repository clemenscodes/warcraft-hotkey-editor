pub mod components;
mod model;
mod view;

pub use view::ClashMarkerView;
mod state;

use components::conflict_position::ConflictPosition;
use components::inline_hotkey_marker::InlineHotkeyMarker;
use components::top_hotkey_marker::TopHotkeyMarker;
use dioxus::prelude::{Element, component, rsx};
use model::ClashMarkerModel;
pub use state::ClashMarker;
use tw_macro::assert_component;

#[component]
pub fn ClashMarker(props: ClashMarkerView) -> Element {
    let model = ClashMarkerModel::from(&props);
    let top_row_state = model.top_row_state;
    match model.marker {
        ClashMarker::Hotkey { label } => match top_row_state {
            true => rsx! {
                TopHotkeyMarker {
                    label,
                }
            },
            false => rsx! {
                InlineHotkeyMarker {
                    label,
                }
            },
        },
        ClashMarker::Position { coordinate } => rsx! {
            ConflictPosition {
                coordinate,
                top_row_state,
            }
        },
    }
}

assert_component!(ClashMarker);
