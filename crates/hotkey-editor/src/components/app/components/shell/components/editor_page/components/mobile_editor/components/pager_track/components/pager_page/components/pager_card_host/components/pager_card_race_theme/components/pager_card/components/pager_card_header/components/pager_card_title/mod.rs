pub mod components;
mod model;
mod view;

pub use view::PagerCardTitleView;
mod style;

use components::card_name::CardName;
use components::pager_card_id::PagerCardId;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PagerCardTitleModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PagerCardTitle(props: PagerCardTitleModel) -> Element {
    let name = props.name;
    let unit_id = props.unit_id;
    rsx! {
        div {
            class: CLASS,
            CardName {
                name,
            }
            PagerCardId {
                unit_id,
            }
        }
    }
}

assert_component!(PagerCardTitle);
