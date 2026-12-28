pub mod components;
mod model;
mod presentation;
mod view;

pub use view::ResolvePagerView;
mod style;

use components::resolve_pager_cards::ResolvePagerCards;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ResolvePagerModel;
use presentation::{ResolvePagerPresentation, use_resolve_pager};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ResolvePager(props: ResolvePagerView) -> Element {
    let model = ResolvePagerModel::from(&props);
    let ResolvePagerPresentation { mount_handler } = use_resolve_pager(&model);
    let section = model.section;
    let obstacles = model.obstacles;
    rsx! {
        section {
            class: CLASS,
            aria_label: "Resolve pager",
            tabindex: "-1",
            onmounted: move |event| mount_handler.call(event),
            ResolvePagerCards {
                section,
                obstacles,
            }
        }
    }
}

assert_component!(ResolvePager);
