pub mod components;
mod model;
mod view;

pub use view::TooltipView;
mod state;

use components::{above, below};
use dioxus::prelude::{Element, component, rsx};
use model::TooltipModel;
pub use state::{TooltipAnchor, TooltipPosition};
use tw_macro::assert_component;

#[component]
pub fn Tooltip(props: TooltipModel) -> Element {
    if props.text.is_empty() {
        return rsx! {};
    }
    match props.tooltip_position {
        TooltipPosition::Above => match props.anchor {
            TooltipAnchor::Left => {
                let text = props.text.clone();
                rsx! {
                    above::left_tooltip::LeftTooltip {
                        text,
                    }
                }
            }
            TooltipAnchor::Center => {
                let text = props.text.clone();
                rsx! {
                    above::center_tooltip::CenterTooltip {
                        text,
                    }
                }
            }
            TooltipAnchor::Right => {
                let text = props.text.clone();
                rsx! {
                    above::right_tooltip::RightTooltip {
                        text,
                    }
                }
            }
        },
        TooltipPosition::Below => match props.anchor {
            TooltipAnchor::Left => {
                let text = props.text.clone();
                rsx! {
                    below::left_tooltip::LeftTooltip {
                        text,
                    }
                }
            }
            TooltipAnchor::Center => {
                let text = props.text.clone();
                rsx! {
                    below::center_tooltip::CenterTooltip {
                        text,
                    }
                }
            }
            TooltipAnchor::Right => {
                let text = props.text.clone();
                rsx! {
                    below::right_tooltip::RightTooltip {
                        text,
                    }
                }
            }
        },
    }
}

assert_component!(Tooltip);
