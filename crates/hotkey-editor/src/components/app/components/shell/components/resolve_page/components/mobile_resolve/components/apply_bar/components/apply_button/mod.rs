mod data;
mod model;
mod view;

pub use view::ApplyButtonView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ApplyButtonModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ApplyButton(props: ApplyButtonModel) -> Element {
    let run_state = props.run_state;
    let onclick = props.onclick;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            disabled: run_state,
            onclick,
            if run_state {
                {data::PROGRESS_LABEL}
            } else {
                {data::APPLY}
            }
        }
    }
}

assert_component!(ApplyButton);
