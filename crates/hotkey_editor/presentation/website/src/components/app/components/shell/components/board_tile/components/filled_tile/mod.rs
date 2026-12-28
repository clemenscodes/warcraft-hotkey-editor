pub mod components;
mod model;
mod presentation;
mod view;

pub use view::FilledTileView;
mod style;

use super::drop_target_ring::DropTargetRing;
use components::ability_fill::AbilityFill;
use components::command_fill::CommandFill;
use components::dragging_source_ghost::DraggingSourceGhost;
use components::framed_tile_icon::FramedTileIcon;
use components::selection_ring::SelectionRing;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FilledTileModel;
use presentation::FilledTilePresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FilledTile(props: FilledTileView) -> Element {
    let model = FilledTileModel::from(&props);
    let FilledTilePresentation {
        ability_state,
        command_activity,
        selection,
        drag_source_state,
        drag_hover,
        icon_source,
        icon_alternative,
    } = FilledTilePresentation::from(model);
    rsx! {
        div {
            class: CLASS,
            AbilityFill {
                activity: ability_state,
            }
            CommandFill {
                activity: command_activity,
            }
            SelectionRing {
                selection,
            }
            FramedTileIcon {
                source: icon_source,
                alternative: icon_alternative,
            }
            DraggingSourceGhost {
                activity: drag_source_state,
            }
            DropTargetRing {
                activity: drag_hover,
            }
        }
    }
}

assert_component!(FilledTile);
