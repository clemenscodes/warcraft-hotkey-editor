mod model;
mod style;
mod view;

pub use view::FightSectionTabView;

use super::section_tab_body::SectionTabBody;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FightSectionTabModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FightSectionTab(props: FightSectionTabModel) -> Element {
    let label = props.label.clone();
    let count = props.count;
    let active = props.active;
    let onclick = props.onclick;
    rsx! {
        div {
            class: CLASS,
            SectionTabBody {
                label,
                count,
                active,
                onclick,
            }
        }
    }
}

assert_component!(FightSectionTab);
