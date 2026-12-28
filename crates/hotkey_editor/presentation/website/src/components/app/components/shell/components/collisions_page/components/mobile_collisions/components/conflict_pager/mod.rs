pub mod components;
mod model;
mod presentation;
mod view;

pub use view::ConflictPagerView;
mod style;

use components::collision_pager_cards::CollisionPagerCards;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictPagerModel;
use presentation::{ConflictPagerPresentation, use_conflict_pager};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictPager(props: ConflictPagerView) -> Element {
    let model = ConflictPagerModel::from(&props);
    let presentation = use_conflict_pager(&model);
    let ConflictPagerPresentation {
        mount_handler,
        content,
    } = presentation;
    rsx! {
        section {
            class: CLASS,
            aria_label: "Collision pager",
            tabindex: "-1",
            onmounted: move |event| mount_handler.call(event),
            CollisionPagerCards {
                content,
            }
        }
    }
}

assert_component!(ConflictPager);
