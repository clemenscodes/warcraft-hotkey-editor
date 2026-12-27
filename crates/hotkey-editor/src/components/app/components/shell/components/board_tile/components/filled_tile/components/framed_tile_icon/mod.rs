mod model;
mod view;

pub use view::FramedTileIconView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FramedTileIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FramedTileIcon(props: FramedTileIconModel) -> Element {
    let Some(src) = props.src else {
        return rsx! {};
    };
    let alt = props.alt;
    rsx! {
        img {
            class: CLASS,
            src,
            alt,
            ondragstart: move |event| event.prevent_default(),
            loading: "lazy",
            decoding: "async",
        }
    }
}

assert_component!(FramedTileIcon);
