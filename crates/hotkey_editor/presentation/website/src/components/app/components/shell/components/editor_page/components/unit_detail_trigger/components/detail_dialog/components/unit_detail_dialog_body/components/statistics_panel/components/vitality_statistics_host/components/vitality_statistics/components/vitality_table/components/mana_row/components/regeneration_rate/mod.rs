pub mod components;
mod model;
mod view;

use components::active_mana_regeneration_gain::ActiveManaRegenerationGain;
use components::muted_mana_regeneration_gain::MutedManaRegenerationGain;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::statistic::figure::{NeutralFigure, StatisticFigure};
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::RegenerationRateModel;
use view::RegenerationRateView;

#[component]
pub fn RegenerationRate(props: RegenerationRateView) -> Element {
    let model = RegenerationRateModel::from(&props);
    let value = model.value;
    let neutral_state = value.neutral_state();
    let text = value.compose_figure_text();
    if neutral_state {
        rsx! {
            MutedManaRegenerationGain {
                text,
            }
        }
    } else {
        rsx! {
            ActiveManaRegenerationGain {
                text,
            }
        }
    }
}

assert_component!(RegenerationRate);
