pub mod components;
mod model;
mod presentation;
mod view;

use components::active_hit_points_regeneration_gain::ActiveHitPointsRegenerationGain;
use components::muted_hit_points_regeneration_gain::MutedHitPointsRegenerationGain;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::statistic::figure::NeutralFigure;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::RegenerationGainModel;
use view::RegenerationGainView;
use presentation::RegenerationGainPresentation;

#[component]
pub fn RegenerationGain(props: RegenerationGainView) -> Element {
    let model = RegenerationGainModel::from(&props);
    let value = model.value;
    let neutral_state = value.neutral_state();
    let RegenerationGainPresentation {
        text,
        mark,
        condition,
    } = RegenerationGainPresentation::from(value);
    if neutral_state {
        rsx! {
            MutedHitPointsRegenerationGain {
                text,
                mark,
                condition,
            }
        }
    } else {
        rsx! {
            ActiveHitPointsRegenerationGain {
                text,
                mark,
                condition,
            }
        }
    }
}

assert_component!(RegenerationGain);
