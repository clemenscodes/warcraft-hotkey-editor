pub mod components;
mod model;
mod view;

pub use view::UnitCardButtonView;

use components::idle_unit_card_button::IdleUnitCardButton;
use components::selected_unit_card_button::SelectedUnitCardButton;
use dioxus::prelude::{Element, component, rsx};
use model::UnitCardButtonModel;
use tw_macro::assert_component;

#[component]
pub fn UnitCardButton(props: UnitCardButtonView) -> Element {
    let model = UnitCardButtonModel::from(&props);
    let icon_path = model.icon_path.clone();
    let display_name = model.display_name.clone();
    let unit_identity = model.unit_identity;
    let click_handler = model.click_handler;
    let key_press_handler = model.key_press_handler;
    match model.selection_state {
        true => rsx! {
            SelectedUnitCardButton {
                icon_path,
                display_name,
                unit_identity,
                click_handler,
                key_press_handler,
            }
        },
        false => rsx! {
            IdleUnitCardButton {
                icon_path,
                display_name,
                unit_identity,
                click_handler,
                key_press_handler,
            }
        },
    }
}

assert_component!(UnitCardButton);
