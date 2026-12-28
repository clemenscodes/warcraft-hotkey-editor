mod model;
mod view;

pub use view::UnitDetailButtonView;
mod style;

use super::portrait_frame::PortraitFrame;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitDetailButtonModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitDetailButton(props: UnitDetailButtonView) -> Element {
    let model = UnitDetailButtonModel::from(&props);
    let source = model.source;
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_label: "Show unit details",
            aria_haspopup: "dialog",
            onclick: click_handler,
            PortraitFrame {
                source,
            }
        }
    }
}

assert_component!(UnitDetailButton);
