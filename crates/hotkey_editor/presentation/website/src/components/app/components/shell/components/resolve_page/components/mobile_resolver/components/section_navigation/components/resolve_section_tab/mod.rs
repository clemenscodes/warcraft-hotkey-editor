pub mod components;
mod model;
mod presentation;
mod view;

pub use view::ResolveSectionTabView;

use crate::components::app::components::shell::components::resolve_page::presentation::MoveCategory;
use components::fight_section_tab::FightSectionTab;
use components::gap_pull_section_tab::GapPullSectionTab;
use components::spill_section_tab::SpillSectionTab;
use components::swap_section_tab::SwapSectionTab;
use dioxus::prelude::{Element, component, rsx};
use model::ResolveSectionTabModel;
use presentation::use_resolve_section_tab;
use tw_macro::assert_component;

#[component]
pub fn ResolveSectionTab(props: ResolveSectionTabView) -> Element {
    let model = ResolveSectionTabModel::from(&props);
    let category = use_resolve_section_tab(&model);
    let label = model.label.clone();
    let count = model.count;
    let activity = model.activity;
    let click_handler = model.click_handler;
    match category {
        MoveCategory::Fight => rsx! {
            FightSectionTab {
                label,
                count,
                activity,
                click_handler,
            }
        },
        MoveCategory::GapPull => rsx! {
            GapPullSectionTab {
                label,
                count,
                activity,
                click_handler,
            }
        },
        MoveCategory::Spill => rsx! {
            SpillSectionTab {
                label,
                count,
                activity,
                click_handler,
            }
        },
        MoveCategory::Swap => rsx! {
            SwapSectionTab {
                label,
                count,
                activity,
                click_handler,
            }
        },
    }
}

assert_component!(ResolveSectionTab);
