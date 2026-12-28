pub mod components;
mod model;
mod presentation;
mod view;

pub use view::DragFollowerGhostView;
mod state;

use components::ability_follower_ghost::AbilityFollowerGhost;
use components::command_follower_ghost::CommandFollowerGhost;
use dioxus::prelude::{Element, component, rsx};
use model::DragFollowerGhostModel;
pub(crate) use presentation::FollowerPresentation;
use state::GhostState;
use tw_macro::assert_component;

#[component]
pub fn DragFollowerGhost(props: DragFollowerGhostView) -> Element {
    let model = DragFollowerGhostModel::from(&props);
    let Some(presentation) = model.presentation else {
        return rsx! {};
    };
    match presentation.state {
        GhostState::Standard => {
            rsx! {
                AbilityFollowerGhost {
                    presentation,
                }
            }
        }
        GhostState::Command => {
            rsx! {
                CommandFollowerGhost {
                    presentation,
                }
            }
        }
    }
}

assert_component!(DragFollowerGhost);
