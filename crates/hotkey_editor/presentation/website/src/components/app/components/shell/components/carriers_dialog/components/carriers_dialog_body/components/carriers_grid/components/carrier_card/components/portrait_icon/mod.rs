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
pub fn PortraitIcon(props: PortraitIconView) -> Element {
    let model = PortraitIconModel::from(&props);
    let content = model.source.map(|source| {
        let source = Some(source);
        let alternative = model.alternative;
        rsx! {
            div {
                class: CLASS,
                FramedIcon {
                    source,
                    alternative,
                    radius: IconRadius::Tile,
                    hover_glow: false,
                    placeholder: false,
                }
            }
        }
    });
    rsx! {
        {content}
    }
}

assert_component!(PortraitIcon);
