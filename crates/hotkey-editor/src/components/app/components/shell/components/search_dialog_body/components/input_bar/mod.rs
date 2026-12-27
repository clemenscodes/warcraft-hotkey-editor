pub mod components;
mod model;
mod view;

pub use view::InputBarView;
mod style;

use crate::components::app::components::shell::components::unit_list_search::components::glyph_icon::GlyphIcon;
use crate::components::app::components::shell::components::unit_list_search::components::unit_list_search_input::UnitListSearchInput;
use components::filter_trigger::FilterTrigger;
use components::search_clear::SearchClear;
use dioxus::prelude::{Element, ReadableExt, component, dioxus_elements, rsx};
use model::InputBarModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InputBar(props: InputBarModel) -> Element {
    let value = props.value;
    let placeholder = props.placeholder;
    let on_input = props.on_input;
    let on_keydown = props.on_keydown;
    let on_clear = props.on_clear;
    let has_text = !value.read().is_empty();
    let active_filter_count = props.active_filter_count;
    let panel_open = props.panel_open;
    let on_toggle_panel = props.on_toggle_panel;
    rsx! {
        div {
            class: CLASS,
            FilterTrigger {
                active: panel_open,
                count: active_filter_count,
                onclick: on_toggle_panel,
            }
            GlyphIcon {}
            UnitListSearchInput {
                value,
                placeholder,
                on_input,
                on_keydown,
            }
            if has_text {
                SearchClear {
                    onclick: on_clear,
                }
            }
        }
    }
}

assert_component!(InputBar);
