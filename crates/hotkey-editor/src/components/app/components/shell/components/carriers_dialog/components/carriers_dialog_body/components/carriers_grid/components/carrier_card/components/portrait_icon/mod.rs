mod model;
mod view;

pub use view::PortraitIconView;
mod style;
use crate::components::app::components::shell::components::framed_icon::{FramedIcon, IconRadius};
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PortraitIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PortraitIcon(props: PortraitIconModel) -> Element {
    let Some(source) = props.src else {
        return rsx! {};
    };
    let src = Some(source);
    let alt = props.alt;
    rsx! {
        div {
            class: CLASS,
            FramedIcon {
                src,
                alt,
                radius: IconRadius::Tile,
                hover_glow: false,
                placeholder: false,
            }
        }
    }
}

assert_component!(PortraitIcon);
