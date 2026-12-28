mod model;
mod view;

pub use view::FramedIconImageView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FramedIconImageModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FramedIconImage(props: FramedIconImageView) -> Element {
    let model = FramedIconImageModel::from(&props);
    let source = model.source;
    let alternative = model.alternative;
    rsx! {
        img {
            class: CLASS,
            src: source,
            alt: alternative,
            loading: "lazy",
            decoding: "async",
        }
    }
}

assert_component!(FramedIconImage);
