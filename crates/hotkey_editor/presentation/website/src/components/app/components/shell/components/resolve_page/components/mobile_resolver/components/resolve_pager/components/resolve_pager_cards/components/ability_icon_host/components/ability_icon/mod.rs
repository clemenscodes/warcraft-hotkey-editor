pub mod components;
mod model;
mod presentation;
mod view;

pub use view::AbilityIconView;

mod style;
use crate::components::app::components::shell::components::carriers_dialog::CarriersDialog;
use components::carrier_badge::CarrierBadge;
use components::fight_icon::FightIcon;
use dioxus::prelude::{
    Callback, Element, ReadableExt, WritableExt, component, dioxus_elements, rsx,
};
use model::AbilityIconModel;
use presentation::{AbilityIconPresentation, use_ability_icon};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AbilityIcon(props: AbilityIconView) -> Element {
    let model = AbilityIconModel::from(&props);
    let AbilityIconPresentation {
        mut open_state,
        icon_source,
        icon_alternative,
        count,
        winner_state,
        title,
        lock_state,
        click_handler,
    } = use_ability_icon(&model);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            disabled: lock_state,
            title,
            onclick: click_handler,
            FightIcon {
                source: icon_source,
                alternative: icon_alternative,
            }
            CarrierBadge {
                count,
                winner_state,
            }
        }
        CarriersDialog {
            ability: open_state.read().clone(),
            close_handler: Callback::new(move |()| open_state.set(None)),
        }
    }
}

assert_component!(AbilityIcon);
