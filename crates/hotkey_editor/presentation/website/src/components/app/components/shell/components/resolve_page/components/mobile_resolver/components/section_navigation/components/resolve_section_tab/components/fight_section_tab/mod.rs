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
pub fn FightSectionTab(props: FightSectionTabView) -> Element {
    let model = FightSectionTabModel::from(&props);
    let label = model.label.clone();
    let count = model.count;
    let activity = model.activity;
    let click_handler = model.click_handler;
    rsx! {
        div {
            class: CLASS,
            SectionTabBody {
                label,
                count,
                activity,
                click_handler,
            }
        }
    }
}

assert_component!(FightSectionTab);
