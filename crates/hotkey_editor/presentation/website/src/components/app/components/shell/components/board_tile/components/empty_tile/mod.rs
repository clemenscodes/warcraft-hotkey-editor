pub mod components;
mod model;
mod presentation;
mod view;

pub use view::EmptyTileView;
mod style;

use super::drop_target_ring::DropTargetRing;
use components::blocked_drop_target_overlay::BlockedDropTargetOverlay;
use components::drop_target_overlay::DropTargetOverlay;
use components::highlight_overlay::HighlightOverlay;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::EmptyTileModel;
use presentation::EmptyTilePresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn EmptyTile(props: EmptyTileView) -> Element {
    let model = EmptyTileModel::from(&props);
    let EmptyTilePresentation {
        drop_target_activity,
        blocked_target_activity,
        highlight_activity,
        drag_hover,
    } = EmptyTilePresentation::from(model);
    rsx! {
        div {
            class: CLASS,
            DropTargetOverlay {
                activity: drop_target_activity,
            }
            BlockedDropTargetOverlay {
                activity: blocked_target_activity,
            }
            HighlightOverlay {
                activity: highlight_activity,
            }
            DropTargetRing {
                activity: drag_hover,
            }
        }
    }
}

assert_component!(EmptyTile);
