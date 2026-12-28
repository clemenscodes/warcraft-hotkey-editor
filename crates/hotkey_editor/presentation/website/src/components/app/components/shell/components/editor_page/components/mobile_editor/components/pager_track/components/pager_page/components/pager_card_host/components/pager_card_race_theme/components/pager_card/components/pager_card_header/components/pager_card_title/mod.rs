pub mod components;
mod model;
mod view;

pub use view::PagerCardTitleView;
mod style;

use components::card_name::CardName;
use components::pager_card_code::PagerCardCode;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PagerCardTitleModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PagerCardTitle(props: PagerCardTitleView) -> Element {
    let model = PagerCardTitleModel::from(&props);
    let name = model.name;
    let unit_identity = model.unit_identity;
    rsx! {
        div {
            class: CLASS,
            CardName {
                name,
            }
            PagerCardCode {
                unit_identity,
            }
        }
    }
}

assert_component!(PagerCardTitle);
