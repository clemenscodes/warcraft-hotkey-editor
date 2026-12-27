mod model;
mod view;

pub use view::LevelFigureView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::LevelFigureModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn LevelFigure(props: LevelFigureModel) -> Element {
    let text = props.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(LevelFigure);
