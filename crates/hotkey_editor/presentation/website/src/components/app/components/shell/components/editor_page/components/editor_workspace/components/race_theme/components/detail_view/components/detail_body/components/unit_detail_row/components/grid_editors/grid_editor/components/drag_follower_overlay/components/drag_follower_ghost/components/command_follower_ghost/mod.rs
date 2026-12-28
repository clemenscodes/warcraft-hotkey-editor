mod model;
mod view;

pub use view::CommandFollowerGhostView;
mod style;

use super::super::presentation::FollowerPresentation;
use super::follower_icon::FollowerIcon;
use super::ghost_badge::GhostBadge;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CommandFollowerGhostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CommandFollowerGhost(props: CommandFollowerGhostView) -> Element {
    let model = CommandFollowerGhostModel::from(&props);
    let FollowerPresentation {
        style,
        badge_state,
        source,
        alternative,
        letter,
        ..
    } = model.presentation;
    rsx! {
        div {
            class: CLASS,
            style,
            FollowerIcon {
                source,
                alternative,
            }
            GhostBadge {
                letter,
                state: badge_state,
            }
        }
    }
}

assert_component!(CommandFollowerGhost);
