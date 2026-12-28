mod model;
mod view;

pub use view::UnbindableNoteView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::UnbindableNoteModel;

#[component]
pub fn UnbindableNote(props: UnbindableNoteView) -> Element {
    let model = UnbindableNoteModel::from(&props);
    let text = model.text;
    rsx! {
        p {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(UnbindableNote);
