mod model;
mod view;

pub use view::FightNameButtonView;
mod style;
use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::resolve_pager::components::resolve_pager_cards::components::name_line::NameLine;
use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::resolve_pager::components::resolve_pager_cards::components::object_code::ObjectCode;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FightNameButtonModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn FightNameButton(props: FightNameButtonView) -> Element {
    let model = FightNameButtonModel::from(&props);
    let name = model.name;
    let object_identity = model.object_identity;
    let object_identity_value = object_identity.text();
    let has_unit = model.has_unit;
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            disabled: !has_unit,
            onclick: click_handler,
            NameLine {
                text: name,
                link_state: has_unit,
            }
            ObjectCode {
                text: object_identity_value,
            }
        }
    }
}

assert_component!(FightNameButton);
