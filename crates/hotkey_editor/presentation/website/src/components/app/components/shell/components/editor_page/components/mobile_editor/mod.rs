pub mod components;
mod presentation;
mod style;

use components::pager_track::PagerTrack;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{MobileEditorPresentation, use_mobile_editor};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MobileEditor() -> Element {
    let presentation = use_mobile_editor();
    let MobileEditorPresentation {
        mount_handler,
        window_pages,
    } = presentation;
    rsx! {
        section {
            class: CLASS,
            aria_label: "Mobile editor",
            tabindex: "-1",
            onmounted: move |event| mount_handler.call(event),
            PagerTrack {
                pages: window_pages,
            }
        }
    }
}

assert_component!(MobileEditor);
