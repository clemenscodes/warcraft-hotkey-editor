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
pub fn ClashMarker(props: ClashMarkerModel) -> Element {
    let is_top = props.is_top;
    match props.marker {
        ClashMarker::Hotkey { label } => match is_top {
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
                is_top,
            }
        },
    }
}

assert_component!(ClashMarker);
