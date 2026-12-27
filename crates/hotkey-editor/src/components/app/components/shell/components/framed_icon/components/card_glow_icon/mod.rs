mod model;
mod view;

pub use view::CardGlowIconView;
mod style;

use crate::components::app::components::shell::components::framed_icon::components::framed_icon_image::FramedIconImage;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CardGlowIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CardGlowIcon(props: CardGlowIconModel) -> Element {
    let Some(source) = props.source else {
        return rsx! {
            div {
                class: CLASS,
            }
        };
    };
    let alt = props.alt;
    rsx! {
        div {
            class: CLASS,
            FramedIconImage {
                source,
                alt,
            }
        }
    }
}

assert_component!(CardGlowIcon);
