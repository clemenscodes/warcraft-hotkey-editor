mod model;
mod view;

pub use view::HelpTermView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HelpTermModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HelpTerm(props: HelpTermView) -> Element {
    let model = HelpTermModel::from(&props);
    let term = model.term.clone();
    rsx! {
        p {
            class: CLASS,
            {term}
        }
    }
}

assert_component!(HelpTerm);
