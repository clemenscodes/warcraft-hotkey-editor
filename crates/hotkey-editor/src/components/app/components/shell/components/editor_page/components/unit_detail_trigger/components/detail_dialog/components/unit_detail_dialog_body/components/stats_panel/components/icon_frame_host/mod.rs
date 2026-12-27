pub mod components;
mod model;
mod view;

pub use view::IconFrameHostView;
mod style;

use components::stat_icon_frame::StatIconFrame;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IconFrameHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IconFrameHost(props: IconFrameHostModel) -> Element {
    let src = props.src;
    let alt = props.alt;
    rsx! {
        div {
            class: CLASS,
            StatIconFrame {
                src,
                alt,
            }
        }
    }
}

assert_component!(IconFrameHost);
