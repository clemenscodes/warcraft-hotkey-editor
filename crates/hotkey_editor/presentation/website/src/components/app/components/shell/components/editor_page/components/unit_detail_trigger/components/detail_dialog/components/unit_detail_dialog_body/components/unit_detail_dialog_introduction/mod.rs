pub mod components;
mod model;
mod view;

pub use view::UnitDetailDialogIntroductionView;
mod style;

use components::description_text::DescriptionText;
use components::unit_detail_dialog_portrait_slot::UnitDetailDialogPortraitSlot;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitDetailDialogIntroductionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitDetailDialogIntroduction(props: UnitDetailDialogIntroductionView) -> Element {
    let model = UnitDetailDialogIntroductionModel::from(&props);
    let portrait_address = model.portrait_address;
    let description_text = model.description_text;
    rsx! {
        div {
            class: CLASS,
            UnitDetailDialogPortraitSlot {
                portrait_address,
            }
            DescriptionText {
                text: description_text,
            }
        }
    }
}

assert_component!(UnitDetailDialogIntroduction);
