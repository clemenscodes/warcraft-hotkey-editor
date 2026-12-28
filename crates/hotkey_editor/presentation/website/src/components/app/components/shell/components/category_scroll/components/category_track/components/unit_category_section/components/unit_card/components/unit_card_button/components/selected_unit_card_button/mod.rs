mod model;
mod view;

pub use view::SelectedUnitCardButtonView;
mod style;

use crate::components::app::components::shell::components::category_scroll::components::category_track::components::unit_category_section::components::unit_card::components::unit_card_button::components::unit_portrait_icon::UnitPortraitIcon;
use crate::components::app::components::shell::components::category_scroll::components::category_track::components::unit_category_section::components::unit_card::components::unit_card_button::components::card_summary::CardSummary;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SelectedUnitCardButtonModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SelectedUnitCardButton(props: SelectedUnitCardButtonView) -> Element {
    let model = SelectedUnitCardButtonModel::from(&props);
    let icon_path = model.icon_path.clone();
    let display_name = model.display_name.clone();
    let icon_display_name = display_name.clone();
    let unit_identity = model.unit_identity;
    let selection_state = true;
    let click_handler = model.click_handler;
    let key_press_handler = model.key_press_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick: click_handler,
            onkeydown: key_press_handler,
            UnitPortraitIcon {
                icon_path,
                display_name: icon_display_name,
            }
            CardSummary {
                display_name,
                unit_identity,
                selection_state,
            }
        }
    }
}

assert_component!(SelectedUnitCardButton);
