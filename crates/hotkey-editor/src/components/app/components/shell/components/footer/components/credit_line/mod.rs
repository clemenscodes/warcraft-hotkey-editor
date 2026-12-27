pub mod components;
mod model;
mod view;

pub use view::CreditLineView;
mod style;

use components::footer_heart::FooterHeart;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CreditLineModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CreditLine(props: CreditLineModel) -> Element {
    let lead = props.lead;
    let tail = props.tail;
    let heart = props.heart;
    rsx! {
        span {
            class: CLASS,
            {lead}
            FooterHeart {
                svg: heart,
            }
            {tail}
        }
    }
}

assert_component!(CreditLine);
