mod model;
mod view;

pub use view::PortraitFrameView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PortraitFrameModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PortraitFrame(props: PortraitFrameModel) -> Element {
    let Some(src) = props.src else {
        return rsx! {};
    };
    rsx! {
        img {
            class: CLASS,
            src,
            alt: "",
            loading: "lazy",
            decoding: "async",
        }
    }
}

assert_component!(PortraitFrame);
