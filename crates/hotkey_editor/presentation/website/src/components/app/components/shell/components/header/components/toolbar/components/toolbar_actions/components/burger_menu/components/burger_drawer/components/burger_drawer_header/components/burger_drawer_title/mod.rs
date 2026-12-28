mod model;
mod view;

mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::BurgerDrawerTitleModel;
use style::CLASS;
use tw_macro::assert_component;
use view::BurgerDrawerTitleView;

#[component]
pub fn BurgerDrawerTitle(props: BurgerDrawerTitleView) -> Element {
    let model = BurgerDrawerTitleModel::from(&props);
    let title = model.title;
    rsx! {
        h2 {
            class: CLASS,
            {title}
        }
    }
}

assert_component!(BurgerDrawerTitle);
