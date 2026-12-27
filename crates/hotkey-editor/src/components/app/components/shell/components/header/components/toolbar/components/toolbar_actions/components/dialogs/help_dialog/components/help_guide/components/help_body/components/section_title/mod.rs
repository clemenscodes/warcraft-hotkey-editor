mod model;
mod view;

pub use view::SectionTitleView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SectionTitleModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SectionTitle(props: SectionTitleModel) -> Element {
    let title = props.title;
    rsx! {
        h3 {
            class: CLASS,
            {title}
        }
    }
}

assert_component!(SectionTitle);
