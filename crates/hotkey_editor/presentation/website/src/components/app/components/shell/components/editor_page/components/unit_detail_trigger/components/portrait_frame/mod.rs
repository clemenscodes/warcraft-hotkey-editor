mod model;
mod view;

pub use view::PortraitFrameView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PortraitFrameModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PortraitFrame(props: PortraitFrameView) -> Element {
    let model = PortraitFrameModel::from(&props);
    let content = model.source.map(|source| {
        rsx! {
            img {
                class: CLASS,
                src: source,
                alt: "",
                loading: "lazy",
                decoding: "async",
            }
        }
    });
    rsx! {
        {content}
    }
}

assert_component!(PortraitFrame);
