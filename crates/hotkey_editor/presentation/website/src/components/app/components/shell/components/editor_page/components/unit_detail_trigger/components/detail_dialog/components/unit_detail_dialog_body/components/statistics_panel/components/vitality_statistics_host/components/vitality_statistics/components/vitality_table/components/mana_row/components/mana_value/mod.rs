pub mod components;
mod model;
mod view;

use components::active_mana_value::ActiveManaValue;
use components::muted_mana_value::MutedManaValue;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::statistic::figure::{NeutralFigure, StatisticFigure};
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::ManaValueModel;
use view::ManaValueView;

#[component]
pub fn ManaValue(props: ManaValueView) -> Element {
    let model = ManaValueModel::from(&props);
    let value = model.value;
    let neutral_state = value.neutral_state();
    let text = value.compose_figure_text();
    if neutral_state {
        rsx! {
            MutedManaValue {
                text,
            }
        }
    } else {
        rsx! {
            ActiveManaValue {
                text,
            }
        }
    }
}

assert_component!(ManaValue);
