pub mod components;
mod model;
mod presentation;
mod view;

pub use view::CollisionKindTabView;
mod style;

use components::collision_kind_tab_count::CollisionKindTabCount;
use components::kind_label::KindLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CollisionKindTabModel;
use presentation::CollisionKindTabPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CollisionKindTab(props: CollisionKindTabView) -> Element {
    let model = CollisionKindTabModel::from(&props);
    let CollisionKindTabPresentation {
        label,
        current_value,
    } = CollisionKindTabPresentation::from(&model);
    let text = label;
    let count = model.count;
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            "aria-current": current_value,
            onclick: click_handler,
            KindLabel {
                text,
            }
            CollisionKindTabCount {
                count,
            }
        }
    }
}

assert_component!(CollisionKindTab);
