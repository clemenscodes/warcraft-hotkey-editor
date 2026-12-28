pub mod components;
mod model;
mod view;

pub use view::PagerCardHeaderView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::UnitDetailTrigger;
use components::pager_card_title::PagerCardTitle;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PagerCardHeaderModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PagerCardHeader(props: PagerCardHeaderView) -> Element {
    let model = PagerCardHeaderModel::from(&props);
    let icon_address = model.icon_address;
    let name = model.name;
    let unit_identity = model.unit_identity;
    rsx! {
        div {
            class: CLASS,
            UnitDetailTrigger {
                icon_address,
                unit_identity,
            }
            PagerCardTitle {
                name,
                unit_identity,
            }
        }
    }
}

assert_component!(PagerCardHeader);
