mod model;
mod presentation;
mod view;

pub use view::UnitListSearchInputView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::UnitListSearchInputModel;
use presentation::{UnitListSearchInputPresentation, use_unit_list_search_input};

#[component]
pub fn UnitListSearchInput(props: UnitListSearchInputView) -> Element {
    let model = UnitListSearchInputModel::from(&props);
    let UnitListSearchInputPresentation {
        value,
        placeholder,
        input_handler,
        keydown_handler,
    } = use_unit_list_search_input(&model);
    rsx! {
        input {
            class: CLASS,
            r#type: "search",
            placeholder,
            value,
            oninput: move |event| input_handler.call(event),
            onkeydown: move |event| keydown_handler.call(event),
        }
    }
}

assert_component!(UnitListSearchInput);
