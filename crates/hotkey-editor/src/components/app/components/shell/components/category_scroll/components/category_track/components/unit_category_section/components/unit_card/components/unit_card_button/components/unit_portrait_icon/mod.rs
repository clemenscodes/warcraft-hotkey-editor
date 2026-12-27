mod model;
mod presentation;
mod view;

pub use view::UnitPortraitIconView;
mod style;

use crate::components::app::components::shell::components::framed_icon::FramedIcon;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitPortraitIconModel;
use presentation::UnitPortraitIconPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitPortraitIcon(props: UnitPortraitIconModel) -> Element {
    let UnitPortraitIconPresentation {
        src,
        alt,
        radius,
        hover_glow,
        placeholder,
    } = UnitPortraitIconPresentation::from(&props);
    rsx! {
        div {
            class: CLASS,
            FramedIcon {
                src,
                alt,
                radius,
                hover_glow,
                placeholder,
            }
        }
    }
}

assert_component!(UnitPortraitIcon);
