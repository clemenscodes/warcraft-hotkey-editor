mod model;
mod view;

pub use view::FightNamePlateView;
mod style;
use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::resolve_pager::components::resolve_pager_cards::components::name_line::NameLine;
use crate::components::app::components::shell::components::resolve_page::components::mobile_resolver::components::resolve_pager::components::resolve_pager_cards::components::object_code::ObjectCode;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FightNamePlateModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn FightNamePlate(props: FightNamePlateView) -> Element {
    let model = FightNamePlateModel::from(&props);
    let name = model.name;
    let object_identity = model.object_identity;
    let object_identity_value = object_identity.text();
    rsx! {
        div {
            class: CLASS,
            NameLine {
                text: name,
                link_state: false,
            }
            ObjectCode {
                text: object_identity_value,
            }
        }
    }
}

assert_component!(FightNamePlate);
