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
pub fn UnitDetailDialogPortraitSlot(props: UnitDetailDialogPortraitSlotView) -> Element {
    let model = UnitDetailDialogPortraitSlotModel::from(&props);
    let portrait_address = model.portrait_address;
    rsx! {
        div {
            class: CLASS,
            PortraitFrame {
                source: portrait_address,
            }
        }
    }
}

assert_component!(UnitDetailDialogPortraitSlot);
