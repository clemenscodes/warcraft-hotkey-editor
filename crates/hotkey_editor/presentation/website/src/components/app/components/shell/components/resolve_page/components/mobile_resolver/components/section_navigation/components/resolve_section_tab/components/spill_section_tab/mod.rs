mod model;
mod style;
mod view;

pub use view::SpillSectionTabView;

use super::section_tab_body::SectionTabBody;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SpillSectionTabModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SpillSectionTab(props: SpillSectionTabView) -> Element {
    let model = SpillSectionTabModel::from(&props);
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

assert_component!(SpillSectionTab);
