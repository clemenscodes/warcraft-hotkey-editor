pub mod components;
mod model;
mod view;

use components::active_mana_regen_gain::ActiveManaRegenGain;
use components::muted_mana_regen_gain::MutedManaRegenGain;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::stats_panel::components::stat_figure::StatFigure;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::RegenerationRateModel;

#[component]
pub fn RegenerationRate(props: RegenerationRateModel) -> Element {
    let value = props.value;
    let is_neutral = value.is_neutral();
    let text = value.display();
    if is_neutral {
        rsx! {
            MutedManaRegenGain {
                text,
            }
        }
    } else {
        rsx! {
            ActiveManaRegenGain {
                text,
            }
        }
    }
}

assert_component!(RegenerationRate);
