mod model;
mod view;

pub use view::PlaceholderIconView;
mod style;

use crate::components::app::components::shell::components::framed_icon::components::framed_icon_image::FramedIconImage;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PlaceholderIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PlaceholderIcon(props: PlaceholderIconView) -> Element {
    let model = PlaceholderIconModel::from(&props);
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

assert_component!(PlaceholderIcon);
