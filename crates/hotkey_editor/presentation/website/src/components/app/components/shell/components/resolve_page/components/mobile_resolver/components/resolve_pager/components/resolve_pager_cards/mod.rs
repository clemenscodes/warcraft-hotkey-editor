pub mod components;
mod model;
mod presentation;
mod view;

pub use view::ResolvePagerCardsView;
mod style;

use components::move_pager_card_host::MovePagerCardHost;
use components::unresolved_pager_card_host::UnresolvedPagerCardHost;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ResolvePagerCardsModel;
use presentation::ResolvePagerCardsPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ResolvePagerCards(props: ResolvePagerCardsView) -> Element {
    let model = ResolvePagerCardsModel::from(&props);
    let ResolvePagerCardsPresentation { moves, obstacles } = ResolvePagerCardsPresentation::from(
        &model,
    );
    rsx! {
        div {
            class: CLASS,
            for move_view in moves {
                MovePagerCardHost {
                    key: "move-{move_view.mover().object_identity()}",
                    move_view,
                }
            }
            for unresolved_view in obstacles {
                UnresolvedPagerCardHost {
                    key: "unresolved-{unresolved_view.ability().object_identity()}",
                    unresolved_view,
                }
            }
        }
    }
}

assert_component!(ResolvePagerCards);
