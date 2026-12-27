pub mod components;
mod model;
mod presentation;
mod view;

pub use view::StatsPanelView;
pub mod stat_icon;
mod style;

use components::attributes_stats_host::AttributesStatsHost;
use components::combat_stats_host::CombatStatsHost;
use components::defense_stats_host::DefenseStatsHost;
use components::vitality_stats_host::VitalityStatsHost;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::StatsPanelModel;
use presentation::{StatsPanelPresentation, use_stats_panel};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn StatsPanel(props: StatsPanelModel) -> Element {
    let StatsPanelPresentation {
        hit_points,
        hit_points_regen,
        mana,
        mana_regen,
        attack,
        armor,
        defense_type,
        effective_hit_points,
        evasion,
        hero,
    } = use_stats_panel(&props);
    rsx! {
        div {
            class: CLASS,
            VitalityStatsHost {
                hit_points,
                hit_points_regen,
                mana,
                mana_regen,
            }
            CombatStatsHost {
                attack,
            }
            DefenseStatsHost {
                armor,
                defense_type,
                effective_hit_points,
                evasion,
            }
            AttributesStatsHost {
                hero,
            }
        }
    }
}

assert_component!(StatsPanel);
