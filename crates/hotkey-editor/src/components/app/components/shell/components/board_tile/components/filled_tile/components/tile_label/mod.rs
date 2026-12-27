mod model;
mod view;

pub use view::TileLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TileLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TileLabel(props: TileLabelModel) -> Element {
    let Some(text) = props.text else {
        return rsx! {};
    };
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(TileLabel);
