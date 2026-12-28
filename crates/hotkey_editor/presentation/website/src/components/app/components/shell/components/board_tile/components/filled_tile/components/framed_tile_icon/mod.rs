mod model;
mod view;

pub use view::FramedTileIconView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FramedTileIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FramedTileIcon(props: FramedTileIconView) -> Element {
    let model = FramedTileIconModel::from(&props);
    let content = model.source.map(|source| {
        let alternative = model.alternative;
        rsx! {
            img {
                class: CLASS,
                src: source,
                alt: alternative,
                ondragstart: move |event| event.prevent_default(),
                loading: "lazy",
                decoding: "async",
            }
        }
    });
    rsx! {
        {content}
    }
}

assert_component!(FramedTileIcon);
