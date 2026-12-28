pub mod components;
mod model;
mod presentation;
mod view;

pub use view::StatisticsPanelView;
pub(crate) mod statistic;
mod style;

use components::attributes_statistics_host::AttributesStatisticsHost;
use components::combat_statistics_host::CombatStatisticsHost;
use components::defense_statistics_host::DefenseStatisticsHost;
use components::vitality_statistics_host::VitalityStatisticsHost;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::StatisticsPanelModel;
use presentation::{StatisticsPanelPresentation, use_statistics_panel};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn StatisticsPanel(props: StatisticsPanelView) -> Element {
    let model = StatisticsPanelModel::from(&props);
    let StatisticsPanelPresentation {
        hit_points,
        hit_points_regeneration,
        mana,
        mana_regeneration,
        attack,
        armor,
        defense_type,
        effective_hit_points,
        evasion,
        hero,
    } = use_statistics_panel(&model);
    rsx! {
        div {
            class: CLASS,
            VitalityStatisticsHost {
                hit_points,
                hit_points_regeneration,
                mana,
                mana_regeneration,
            }
            CombatStatisticsHost {
                attack,
            }
            DefenseStatisticsHost {
                armor,
                defense_type,
                effective_hit_points,
                evasion,
            }
            AttributesStatisticsHost {
                hero,
            }
        }
    }
}

assert_component!(StatisticsPanel);
