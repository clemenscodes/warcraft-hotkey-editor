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
pub fn CreditLine(props: CreditLineView) -> Element {
    let model = CreditLineModel::from(&props);
    let leading_text = model.leading_text;
    let tail = model.tail;
    let heart = model.heart;
    rsx! {
        span {
            class: CLASS,
            {leading_text}
            FooterHeart {
                graphic: heart,
            }
            {tail}
        }
    }
}

assert_component!(CreditLine);
