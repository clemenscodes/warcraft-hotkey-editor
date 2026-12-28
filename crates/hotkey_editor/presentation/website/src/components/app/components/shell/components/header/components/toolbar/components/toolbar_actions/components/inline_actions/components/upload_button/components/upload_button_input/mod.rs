mod model;
mod view;

pub use view::UploadButtonInputView;
mod style;

use crate::services::files::upload::UPLOAD_INPUT_ELEMENT_IDENTITY;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UploadButtonInputModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UploadButtonInput(props: UploadButtonInputView) -> Element {
    let model = UploadButtonInputModel::from(&props);
    let change_handler = model.change_handler;
    rsx! {
        input {
            id: UPLOAD_INPUT_ELEMENT_IDENTITY,
            class: CLASS,
            r#type: "file",
            accept: ".txt,text/plain",
            onchange: move |event| change_handler.call(event),
        }
    }
}

assert_component!(UploadButtonInput);
