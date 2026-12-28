mod model;
mod view;

pub use view::AbilityFollowerGhostView;
mod style;

use super::super::presentation::FollowerPresentation;
use super::follower_icon::FollowerIcon;
use super::ghost_badge::GhostBadge;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AbilityFollowerGhostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AbilityFollowerGhost(props: AbilityFollowerGhostView) -> Element {
    let model = AbilityFollowerGhostModel::from(&props);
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

assert_component!(AbilityFollowerGhost);
