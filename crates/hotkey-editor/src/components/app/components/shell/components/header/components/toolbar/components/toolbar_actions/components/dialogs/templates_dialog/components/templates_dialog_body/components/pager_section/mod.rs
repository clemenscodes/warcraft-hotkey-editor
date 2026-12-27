pub mod components;
mod model;
mod presentation;
mod view;

pub use view::PagerSectionView;
mod style;

use components::template_pager_track::TemplatePagerTrack;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PagerSectionModel;
use presentation::{PagerSectionPresentation, use_pager_section};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PagerSection(props: PagerSectionModel) -> Element {
    let PagerSectionPresentation { cards, on_mount } = use_pager_section(&props);
    rsx! {
        section {
            class: CLASS,
            aria_label: "Layout templates",
            tabindex: "-1",
            onmounted: move |event| on_mount.call(event),
            TemplatePagerTrack {
                cards,
            }
        }
    }
}

assert_component!(PagerSection);
