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
pub fn PagerSection(props: PagerSectionView) -> Element {
    let model = PagerSectionModel::from(&props);
    let PagerSectionPresentation {
        cards,
        mount_handler,
    } = use_pager_section(&model);
    rsx! {
        section {
            class: CLASS,
            aria_label: "Layout templates",
            tabindex: "-1",
            onmounted: move |event| mount_handler.call(event),
            TemplatePagerTrack {
                cards,
            }
        }
    }
}

assert_component!(PagerSection);
