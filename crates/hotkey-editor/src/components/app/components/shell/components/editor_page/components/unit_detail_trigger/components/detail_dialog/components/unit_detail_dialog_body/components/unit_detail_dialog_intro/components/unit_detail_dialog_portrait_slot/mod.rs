mod model;
mod view;

pub use view::UnitDetailDialogPortraitSlotView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitDetailDialogPortraitSlotModel;
use style::CLASS;
use tw_macro::assert_component;

use super::super::super::super::super::super::super::portrait_frame::PortraitFrame;

#[component]
pub fn UnitDetailDialogPortraitSlot(props: UnitDetailDialogPortraitSlotModel) -> Element {
    let portrait_url = props.portrait_url;
    rsx! {
        div {
            class: CLASS,
            PortraitFrame {
                src: portrait_url,
            }
        }
    }
}

assert_component!(UnitDetailDialogPortraitSlot);
