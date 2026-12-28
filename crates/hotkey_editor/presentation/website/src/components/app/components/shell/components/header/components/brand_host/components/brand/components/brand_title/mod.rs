mod model;
mod view;

pub use view::BrandTitleView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::BrandTitleModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn BrandTitle(props: BrandTitleView) -> Element {
    let model = BrandTitleModel::from(&props);
    let title = model.title;
    rsx! {
        h1 {
            class: CLASS,
            {title}
        }
    }
}

assert_component!(BrandTitle);
