mod model;
mod view;

mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ActiveManaValueModel;
use style::CLASS;
use tw_macro::assert_component;
use view::ActiveManaValueView;

#[component]
pub fn ActiveManaValue(props: ActiveManaValueView) -> Element {
    let model = ActiveManaValueModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(ActiveManaValue);
