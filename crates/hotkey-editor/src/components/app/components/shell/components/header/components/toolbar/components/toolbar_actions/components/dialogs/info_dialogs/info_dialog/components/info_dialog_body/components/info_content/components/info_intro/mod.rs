mod model;
mod view;

pub use view::InfoIntroView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InfoIntroModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InfoIntro(props: InfoIntroModel) -> Element {
    let intro = props.intro;
    rsx! {
        p {
            class: CLASS,
            "{intro}"
        }
    }
}

assert_component!(InfoIntro);
