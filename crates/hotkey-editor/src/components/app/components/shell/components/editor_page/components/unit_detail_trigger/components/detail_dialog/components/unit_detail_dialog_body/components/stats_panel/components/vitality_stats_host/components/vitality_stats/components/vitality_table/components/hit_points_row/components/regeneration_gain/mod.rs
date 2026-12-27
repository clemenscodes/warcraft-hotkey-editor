pub mod components;
mod model;
mod presentation;
mod view;

use components::active_hit_points_regen_gain::ActiveHitPointsRegenGain;
use components::muted_hit_points_regen_gain::MutedHitPointsRegenGain;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::stats_panel::components::stat_figure::StatFigure;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::RegenerationGainModel;
use presentation::RegenerationGainPresentation;

#[component]
pub fn RegenerationGain(props: RegenerationGainModel) -> Element {
    let value = props.value;
    let is_neutral = value.is_neutral();
    let RegenerationGainPresentation {
        text,
        mark,
        condition,
    } = RegenerationGainPresentation::from(value);
    if is_neutral {
        rsx! {
            MutedHitPointsRegenGain {
                text,
                mark,
                condition,
            }
        }
    } else {
        rsx! {
            ActiveHitPointsRegenGain {
                text,
                mark,
                condition,
            }
        }
    }
}

assert_component!(RegenerationGain);
