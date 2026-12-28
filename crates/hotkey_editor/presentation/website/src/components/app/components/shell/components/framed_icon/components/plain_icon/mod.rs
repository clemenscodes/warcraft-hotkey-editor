mod model;
mod view;

pub use view::PlainIconView;
mod style;

use crate::components::app::components::shell::components::framed_icon::components::framed_icon_image::FramedIconImage;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PlainIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PlainIcon(props: PlainIconView) -> Element {
    let model = PlainIconModel::from(&props);
    let alternative = model.alternative;
    let image = model.source.map(|source| {
        rsx! {
            FramedIconImage {
                source,
                alternative,
            }
        }
    });
    rsx! {
        div {
            class: CLASS,
            {image}
        }
    }
}

assert_component!(PlainIcon);
