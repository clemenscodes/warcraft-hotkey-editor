mod data;
mod model;
mod view;

pub use view::AdoptionButtonView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AdoptionButtonModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AdoptionButton(props: AdoptionButtonView) -> Element {
    let model = AdoptionButtonModel::from(&props);
    let adoption_state = model.adoption_state;
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            disabled: adoption_state,
            onclick: click_handler,
            if adoption_state {
                {data::PROGRESS_LABEL}
            } else {
                {data::ADOPTION}
            }
        }
    }
}

assert_component!(AdoptionButton);
