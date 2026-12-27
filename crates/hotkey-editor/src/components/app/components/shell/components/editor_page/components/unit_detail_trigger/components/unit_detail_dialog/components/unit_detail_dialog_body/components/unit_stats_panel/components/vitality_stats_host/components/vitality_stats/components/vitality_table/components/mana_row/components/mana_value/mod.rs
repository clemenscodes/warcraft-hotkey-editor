pub mod components;
mod model;
mod view;

use components::active_mana_value::ActiveManaValue;
use components::muted_mana_value::MutedManaValue;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::unit_detail_dialog::components::unit_detail_dialog_body::components::unit_stats_panel::components::stat_figure::StatFigure;
use dioxus::prelude::{Element, component, rsx};
use tw_macro::assert_component;
use model::ManaValueModel;

#[component]
pub fn ManaValue(props: ManaValueModel) -> Element {
    let value = props.value;
    let is_neutral = value.is_neutral();
    let text = value.display();
    if is_neutral {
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
